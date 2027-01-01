# telemetry Specification

## Purpose
The telemetry of the server. It covers where the server sends traces and metrics over OTLP, which spans and metrics it makes, and what never goes into them.

## Requirements

### Requirement: No endpoint means no export
With no endpoint from `server.toml` and no endpoint variable, the server SHALL export nothing. It SHALL serve and stop as it does without this capability, and its stderr SHALL hold no line about telemetry.

#### Scenario: A server with no endpoint
- **GIVEN** an empty configuration directory, and no `OTEL_*` variable in the environment
- **WHEN** a server with the fake world `alpha/aria` starts, serves one `Send`, and gets SIGTERM
- **THEN** the exit status is 0
- **AND** stderr holds only the line that starts with `mu server: serving the API on`

### Requirement: The endpoint of server.toml
The table `[telemetry]` of `server.toml` SHALL accept the field `endpoint`, the base URL of an OTLP/HTTP collector. The server SHALL send traces with `POST` to the path `v1/traces` under that URL, and metrics with `POST` to the path `v1/metrics`, as protobuf. One trailing slash of the URL SHALL NOT double the slash before the path. At the stop, the server SHALL send the data that it holds before it exits.

#### Scenario: Traces and metrics reach the collector
- **GIVEN** a fake collector at `http://127.0.0.1:<port>`, and `server.toml` sets `[telemetry] endpoint = "http://127.0.0.1:<port>"`
- **WHEN** a server with the fake world `alpha/aria` starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got at least one `POST /v1/traces` and at least one `POST /v1/metrics`, each with the content type `application/x-protobuf`
- **AND** the exit status is 0

#### Scenario: A base URL with a trailing slash
- **GIVEN** a fake collector, and `server.toml` sets `[telemetry] endpoint = "http://127.0.0.1:<port>/"`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got `POST /v1/traces` and `POST /v1/metrics`

#### Scenario: The log lines stay
- **GIVEN** a fake collector, and `server.toml` names it
- **WHEN** a server starts and gets SIGTERM
- **THEN** stderr holds the line that starts with `mu server: serving the API on`

### Requirement: Each field of server.toml is known
`server.toml` SHALL hold only the table `telemetry`, and that table SHALL hold only `endpoint`, `protocol` and `certificate`. An unknown table or field SHALL stop the start. So SHALL a value of the wrong type. The server SHALL write an error that names `server.toml` and the field, and exit with status 1. A `server.toml` that cannot be read SHALL stop the start with an error that names its path.

#### Scenario: An unknown field
- **GIVEN** `server.toml` sets `[telemetry] endpont = "http://127.0.0.1:4318"`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml` and `telemetry.endpont`
- **AND** the exit status is 1

#### Scenario: A configuration directory that is a file
- **GIVEN** `MU_CONFIG` names a regular file
- **WHEN** the user runs `mu server`
- **THEN** stderr names the path of that file
- **AND** the exit status is 1

#### Scenario: An unknown table
- **GIVEN** `server.toml` holds the table `[logging]`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml` and `logging`
- **AND** the exit status is 1

#### Scenario: A value of the wrong type
- **GIVEN** `server.toml` sets `[telemetry] endpoint = 4318`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml` and `telemetry.endpoint`
- **AND** the exit status is 1

### Requirement: The endpoint of server.toml is a plain http or https URL
An `endpoint` in `server.toml` that is not a URL SHALL stop the start. So SHALL a scheme other than `http` and `https`, an endpoint with a query or a fragment, and an endpoint with a user or a password. The server SHALL write an error that names `server.toml` and the field, and exit with status 1.

#### Scenario: An endpoint that is not a URL
- **GIVEN** `server.toml` sets `[telemetry] endpoint = "not a url"`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml` and `telemetry.endpoint`
- **AND** the exit status is 1

#### Scenario: An endpoint with a query
- **GIVEN** `server.toml` sets `[telemetry] endpoint = "http://127.0.0.1:4318?tenant=a"`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml` and `telemetry.endpoint`
- **AND** the exit status is 1

#### Scenario: An endpoint with a password
- **GIVEN** `server.toml` sets `[telemetry] endpoint = "https://u:hunter2@127.0.0.1:4318"`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml` and `telemetry.endpoint`
- **AND** stderr does not hold `hunter2`
- **AND** the exit status is 1

#### Scenario: An endpoint with another scheme
- **GIVEN** `server.toml` sets `[telemetry] endpoint = "ftp://collector.example:4318"`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml`, `telemetry.endpoint` and `ftp`
- **AND** the exit status is 1

### Requirement: The standard variables
The server SHALL read `OTEL_EXPORTER_OTLP_ENDPOINT` as a base URL, the same as the field `endpoint`. A value of that variable SHALL win over `server.toml`. `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` and `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` SHALL each be the full URL of one signal. The server SHALL add no path to them, and each SHALL win over the base URL for its signal. An empty variable SHALL count as unset.

#### Scenario: The variable wins over the file
- **GIVEN** the fake collectors A and B, `server.toml` names A, and `OTEL_EXPORTER_OTLP_ENDPOINT` names B
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** B got `POST /v1/traces` and `POST /v1/metrics`
- **AND** A got no request

#### Scenario: The endpoint of the traces
- **GIVEN** a fake collector, and `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` is `http://127.0.0.1:<port>/custom/traces`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got `POST /custom/traces`
- **AND** it got no request to `/v1/metrics`

#### Scenario: The endpoint of the metrics
- **GIVEN** a fake collector, and `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` is `http://127.0.0.1:<port>/custom/metrics`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got `POST /custom/metrics`
- **AND** it got no request to `/v1/traces`

#### Scenario: An empty variable
- **GIVEN** a fake collector, `server.toml` names it, and `OTEL_EXPORTER_OTLP_ENDPOINT` is empty
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got `POST /v1/traces`

### Requirement: The server reports a variable that the library ignores
When the OpenTelemetry library reports that it ignores the value of a variable at the start, the server SHALL write that report to stderr as a line that names the variable. The library reports this for the compression and the temporality. The server does not check the other variables that the library reads itself.

#### Scenario: A value that the library ignores
- **GIVEN** a fake collector, `server.toml` names it, and `OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE` is `deltaa`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** stderr names `OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE`

### Requirement: Each endpoint variable is checked
Each of the three endpoint variables SHALL pass the check of the field `endpoint`: a URL with the scheme `http` or `https`, and a host. A bad value SHALL stop the start with an error that names the variable, and the exit status SHALL be 1. Each telemetry variable that the server reads SHALL be UTF-8, except `OTEL_EXPORTER_OTLP_CERTIFICATE`, which is a path. A value that is not UTF-8 SHALL stop the start with an error that names the variable.

#### Scenario: A bad variable
- **GIVEN** `OTEL_EXPORTER_OTLP_ENDPOINT` is `ftp://collector.example:4318`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `OTEL_EXPORTER_OTLP_ENDPOINT` and `ftp`
- **AND** the exit status is 1

#### Scenario: A bad variable of one signal
- **GIVEN** one of `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` and `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` is `ftp://collector.example:4318/v1/x`, or is `not a url`
- **WHEN** the user runs `mu server`
- **THEN** stderr names that variable
- **AND** the exit status is 1

#### Scenario: A variable that is not UTF-8
- **GIVEN** `OTEL_EXPORTER_OTLP_ENDPOINT` holds the byte `0xff`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `OTEL_EXPORTER_OTLP_ENDPOINT` and `UTF-8`
- **AND** the exit status is 1

### Requirement: The variable that turns the export off
`OTEL_SDK_DISABLED` with the value `true`, in any case, SHALL turn the export off, whatever the endpoint. The server SHALL then read and check no other telemetry variable and no value of `[telemetry]`. An unknown table or field, or a value of the wrong type, in `server.toml` SHALL still stop the start.

#### Scenario: The export is off
- **GIVEN** a fake collector, `server.toml` names it, and `OTEL_SDK_DISABLED` is `TRUE`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got no request
- **AND** the exit status is 0

#### Scenario: The export is off with a bad variable
- **GIVEN** `OTEL_SDK_DISABLED` is `true`, and `OTEL_EXPORTER_OTLP_ENDPOINT` is `ftp://collector.example:4318`
- **WHEN** a server starts and gets SIGTERM
- **THEN** the exit status is 0

#### Scenario: The export is off with an unknown field
- **GIVEN** `OTEL_SDK_DISABLED` is `true`, and `server.toml` sets `[telemetry] endpont = "http://127.0.0.1:4318"`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml` and `telemetry.endpont`
- **AND** the exit status is 1

### Requirement: A value of OTEL_SDK_DISABLED that is not true or false
A value of `OTEL_SDK_DISABLED` other than `true`, `false` or empty, in any case, SHALL leave the export as the other settings make it. While a signal is exported, the server SHALL then write a warning that names `OTEL_SDK_DISABLED`. With no export, it SHALL write no such warning.

#### Scenario: A value that is not true or false
- **GIVEN** a fake collector, `server.toml` names it, and `OTEL_SDK_DISABLED` is `1`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** stderr names `OTEL_SDK_DISABLED`
- **AND** the collector got requests

#### Scenario: A value that is not true or false, with no endpoint
- **GIVEN** no `server.toml`, no endpoint variable, and `OTEL_SDK_DISABLED` is `1`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** stderr holds only the serving line

### Requirement: The variable that names the service
The resource of each export SHALL carry `service.name`. If `OTEL_SERVICE_NAME` is set and not empty, its value SHALL be that variable. Otherwise, its value SHALL be `mu`.

#### Scenario: The default service name
- **GIVEN** a fake collector that `server.toml` names, and no `OTEL_SERVICE_NAME`
- **WHEN** a server starts and gets SIGTERM
- **THEN** each export that the collector got has the resource attribute `service.name` with the value `mu`

#### Scenario: An empty service name
- **GIVEN** a fake collector that `server.toml` names, and `OTEL_SERVICE_NAME` is empty
- **WHEN** a server starts and gets SIGTERM
- **THEN** each export that the collector got has the resource attribute `service.name` with the value `mu`

#### Scenario: A service name from the variable
- **GIVEN** a fake collector that `server.toml` names, and `OTEL_SERVICE_NAME` is `mu-desk`
- **WHEN** a server starts and gets SIGTERM
- **THEN** each export that the collector got has the resource attribute `service.name` with the value `mu-desk`

### Requirement: The protocol of the export
The protocol SHALL be `http/protobuf` or `grpc`, and `http/protobuf` by default. The field `protocol` of `[telemetry]` SHALL set it. `OTEL_EXPORTER_OTLP_PROTOCOL` SHALL win over the field, and `OTEL_EXPORTER_OTLP_TRACES_PROTOCOL` and `OTEL_EXPORTER_OTLP_METRICS_PROTOCOL` SHALL each win for its signal. With `grpc`, the server SHALL call the OTLP gRPC services at the endpoint, with no path added.

#### Scenario: gRPC from the file
- **GIVEN** a fake gRPC collector at `http://127.0.0.1:<port>`, and `server.toml` sets that endpoint and `protocol = "grpc"`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got at least one call of `TraceService/Export` and one of `MetricsService/Export`

#### Scenario: The variable wins over the protocol of the file
- **GIVEN** a fake gRPC collector that `server.toml` names with `protocol = "http/protobuf"`, and `OTEL_EXPORTER_OTLP_PROTOCOL` is `grpc`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got at least one call of `TraceService/Export`

#### Scenario: The protocol of one signal
- **GIVEN** a fake HTTP collector that `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` names, a fake gRPC collector that `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` names, and `OTEL_EXPORTER_OTLP_METRICS_PROTOCOL` is `grpc`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the HTTP collector got a `POST` with traces at the path of its variable
- **AND** the gRPC collector got a call of `MetricsService/Export`

### Requirement: An unknown protocol is refused
While a signal has an endpoint, a protocol other than `http/protobuf` and `grpc` SHALL stop the start. The error SHALL name its source, the field or the variable, and the exit status SHALL be 1. The error SHALL NOT hold the value, because a URL in the wrong place can hold a password. With the export off, the server SHALL NOT read the protocol.

#### Scenario: The protocol http/json
- **GIVEN** a fake collector that `server.toml` names, and `OTEL_EXPORTER_OTLP_PROTOCOL` is `http/json`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `OTEL_EXPORTER_OTLP_PROTOCOL`
- **AND** stderr does not hold `http/json`
- **AND** the exit status is 1

#### Scenario: An unknown protocol in the file
- **GIVEN** `server.toml` sets `endpoint = "http://127.0.0.1:4318"` and `protocol = "thrift"`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml` and `telemetry.protocol`
- **AND** the exit status is 1

#### Scenario: An unknown protocol with the export off
- **GIVEN** an empty configuration directory, no endpoint variable, and `OTEL_EXPORTER_OTLP_PROTOCOL` is `http/json`
- **WHEN** a server starts and gets SIGTERM
- **THEN** the exit status is 0

### Requirement: A gRPC endpoint holds no path
With the protocol `grpc`, the endpoint that a signal uses SHALL hold no path other than `/`, and no query. The gRPC client sends only the scheme and the host. Such an endpoint SHALL stop the start with an error that names its source, and the exit status SHALL be 1.

#### Scenario: A gRPC endpoint with a path
- **GIVEN** `server.toml` sets `endpoint = "http://127.0.0.1:4317/otel"` and `protocol = "grpc"`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml` and `telemetry.endpoint`
- **AND** the exit status is 1

### Requirement: TLS for an https endpoint
An endpoint with the scheme `https` SHALL use TLS, for both protocols. The server SHALL trust the root certificates of the system. The server SHALL NOT export to a collector whose certificate it does not trust.

#### Scenario: gRPC with TLS
- **GIVEN** a fake gRPC collector over TLS with a certificate from a test authority
- **AND** `server.toml` sets its `https://` endpoint and `protocol = "grpc"`
- **AND** `OTEL_EXPORTER_OTLP_CERTIFICATE` names the file of that authority
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got a call of `TraceService/Export`

#### Scenario: A collector that the server does not trust
- **GIVEN** a fake HTTPS collector with a certificate from a test authority, and `server.toml` sets its `https://` endpoint and no `certificate`
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got no complete request
- **AND** the exit status is 0

### Requirement: A certificate file adds trusted certificates
For an `https` endpoint, the server SHALL also trust the PEM certificates of the file that the field `certificate` names. `OTEL_EXPORTER_OTLP_CERTIFICATE` SHALL win over the field. A relative path in the field SHALL start at the configuration directory. A certificate of the file that does not parse SHALL stop the start, for both protocols.

#### Scenario: HTTPS with a certificate file
- **GIVEN** a fake HTTPS collector with a certificate from a test authority
- **AND** `server.toml` sets its `https://` endpoint, and `certificate` names the file of that authority
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got `POST /v1/traces` and `POST /v1/metrics`

#### Scenario: A relative certificate path
- **GIVEN** a fake HTTPS collector with a certificate from a test authority
- **AND** `server.toml` sets its `https://` endpoint and `certificate = "certs/ca.pem"`, and `certs/ca.pem` in the configuration directory is the file of that authority
- **WHEN** a server starts, serves one `Send`, and gets SIGTERM
- **THEN** the collector got `POST /v1/traces`

#### Scenario: A missing certificate file
- **GIVEN** `server.toml` sets an endpoint and `certificate = "/nonexistent/ca.pem"`
- **WHEN** the user runs `mu server`
- **THEN** stderr names `server.toml`, `telemetry.certificate` and `/nonexistent/ca.pem`
- **AND** the exit status is 1

#### Scenario: A file that holds no certificate
- **GIVEN** an endpoint in `server.toml`, and `OTEL_EXPORTER_OTLP_CERTIFICATE` names a file that holds no PEM certificate
- **WHEN** the user runs `mu server`
- **THEN** stderr names `OTEL_EXPORTER_OTLP_CERTIFICATE`
- **AND** the exit status is 1

#### Scenario: A certificate that does not parse
- **GIVEN** an `https` endpoint, with `http/protobuf` and then with `grpc`
- **AND** `OTEL_EXPORTER_OTLP_CERTIFICATE` names a file with a `CERTIFICATE` section whose bytes are not a certificate
- **WHEN** the user runs `mu server`
- **THEN** stderr names `OTEL_EXPORTER_OTLP_CERTIFICATE` and the path of the file
- **AND** the exit status is 1

### Requirement: A span for each API call
The server SHALL make one span for each call that reaches its handler, or that it refuses for its scope or its missing caller. Its name SHALL be `mu.v1.<service>/<method>`. It SHALL carry `rpc.system`, `rpc.service` and `rpc.method`. An allowed call that names a listed world SHALL carry `mu.world.name`. If the handler or the check returns an error, it SHALL have the status `error` and `rpc.connect_rpc.error_code`. The span of a call that gives a stream SHALL end when the call returns the stream.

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
- **WHEN** a client calls `Connect` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which the server does not list, and the server gets SIGTERM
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

### Requirement: No password and no line text in the telemetry
No span, attribute, event, metric, resource or log line SHALL hold the password of a world, the text of a line or the text of a query. The server SHALL put only ids, names, numbers and states in the telemetry.

#### Scenario: The password stays out
- **GIVEN** a fake collector that `server.toml` names, and the fake world `alpha/aria` reads its password `s3cret-pw` from `ALPHA_PW`
- **WHEN** the world logs in, a client calls `Send` for `alpha/aria` with the text `say s3cret-pw`, and the server gets SIGTERM
- **THEN** no byte sequence of any request that the collector got holds `s3cret-pw`
- **AND** no line of stderr holds `s3cret-pw`

#### Scenario: The line text stays out
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `Send` for `alpha/aria` with the text `say marker-7f3a`, and the server gets SIGTERM
- **THEN** no byte sequence of any request that the collector got holds `marker-7f3a`

#### Scenario: The query stays out
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `marker-9c2e`, and the server gets SIGTERM
- **THEN** no byte sequence of any request that the collector got holds `marker-9c2e`
- **AND** no line of stderr holds `marker-9c2e`

#### Scenario: The query of a refused search stays out
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `SearchLines` for `alpha/aria` with a query of `marker-9c2e` and then 1020 letters `a`, and the server gets SIGTERM
- **THEN** the call fails with `invalid_argument`
- **AND** no byte sequence of any request that the collector got holds `marker-9c2e`, and no line of stderr holds it

### Requirement: A slow collector does not slow a world
The export SHALL run apart from the engine, with a bounded queue. When the queue is full, the server SHALL drop the new data. A collector that does not answer SHALL NOT delay a command. At the stop, the server SHALL wait for the export at most five seconds, then exit.

#### Scenario: A collector that never answers
- **GIVEN** a fake collector that accepts each connection and never answers, and `server.toml` names it
- **WHEN** a client calls `Send` for the fake world `alpha/aria` 2100 times, so that the spans fill the queue
- **THEN** each call returns a sequence number
- **AND** after SIGTERM, the server exits with status 0 within seven seconds of the signal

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

### Requirement: A span for a migration of the journal
WHEN the server moves a journal file to a new format, it SHALL make one span named `journal.migration`. The span SHALL carry `mu.journal.format.from` and `mu.journal.format.to`, as numbers. The span of a migration that fails SHALL have the status `error`. The span SHALL NOT carry the path of the file or the text of an event.

#### Scenario: The span of a migration
- **GIVEN** `<dir>/j.db` is a journal file of the format 1, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 1 and `mu.journal.format.to` equal to 5

#### Scenario: The span of a move from the format 2
- **GIVEN** `<dir>/j.db` is a journal file of the format 2, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 2 and `mu.journal.format.to` equal to 5

#### Scenario: No span for a current file
- **GIVEN** `<dir>/j.db` is a journal file of the format 5, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got no span named `journal.migration`

#### Scenario: The span of a move from the format 3
- **GIVEN** `<dir>/j.db` is a journal file of the format 3, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 3 and `mu.journal.format.to` equal to 5

#### Scenario: The span of a move from the format 4
- **GIVEN** `<dir>/j.db` is a journal file of the format 4, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 4 and `mu.journal.format.to` equal to 5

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

### Requirement: No URL of a picture in the telemetry
No span, attribute, event, metric or log line of the server SHALL hold the URL of a picture, or the host of it.

#### Scenario: The URL stays out
- **GIVEN** a server that exports to a fake collector, and an event that names `https://10.77.88.99/marker-9c1d.png`
- **WHEN** a client calls `GetImage` for it, the fetch fails, and the server gets SIGTERM
- **THEN** no request that the collector got and no line of stderr holds `10.77.88.99` or `marker-9c1d`

#### Scenario: The URL stays out of an error of the connection
- **GIVEN** a server that exports to a fake collector, and an event that names `https://localhost/marker-9c1d.png`
- **WHEN** a client calls `GetImage` for it, the fetch fails at the name, and the server gets SIGTERM
- **THEN** no request that the collector got and no line of stderr holds `marker-9c1d`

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

### Requirement: An API span names its listener and its scope
The span of each API call with a caller SHALL carry `mu.listener`, the listener that the call came through, and `mu.scope`, the scope of its caller. The value of `mu.listener` SHALL be `unix` for the Unix socket and `iroh` for a device over iroh. The span of a call of a paired device SHALL also carry `mu.device`, the name of the device. The values of `mu.scope` SHALL be `read`, `play` and `owner`.

#### Scenario: A call on the Unix socket
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `Send` for `alpha/aria` on the Unix socket, and the server gets SIGTERM
- **THEN** the span named `mu.v1.PlayService/Send` has `mu.listener` equal to `unix` and `mu.scope` equal to `owner`

#### Scenario: A stream on the Unix socket
- **GIVEN** a server that exports to a fake collector
- **WHEN** a client subscribes on the Unix socket, and the server gets SIGTERM
- **THEN** the span named `mu.v1.ViewService/Subscribe` has `mu.listener` equal to `unix` and `mu.scope` equal to `owner`

#### Scenario: A call of a paired device
- **GIVEN** a server that exports to a fake collector, and the paired device `laptop` with the scope `play`
- **WHEN** `laptop` runs `mu config show`, and the server gets SIGTERM
- **THEN** the span named `mu.v1.ViewService/GetClientConfig` has `mu.listener` equal to `iroh`, `mu.scope` equal to `play` and `mu.device` equal to `laptop`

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

### Requirement: No key and no link in the telemetry
No span, attribute, event, metric, resource or log line SHALL hold a private key, an iroh key, the link of a pairing, its token, its code, or the network address of a device. The server SHALL name a device by its name, and by its id only in the path of its settings file. The log SHALL hold no line of the iroh library and of its network crates.

#### Scenario: A pairing with an export
- **GIVEN** a server that exports to a fake collector
- **WHEN** `laptop` and `tablet` pair, `laptop` runs `mu config show`, is revoked and runs it again, and the server gets SIGTERM
- **THEN** no byte sequence of any request that the collector got, and no line of stderr of the server, holds the link, its token, the code, a private key or an iroh key of either side in raw bytes, in hex, in base32 or in base64, or the address and port of the device

### Requirement: Metrics of the devices
The server SHALL export the gauge `mu.devices.connected`, the number of the paired devices with an open connection. It SHALL export the sum `mu.device.handshakes` with `mu.handshake.outcome` equal to `accepted`, `refused` or `timeout`. It SHALL export the sum `mu.pairings` with `mu.pairing.outcome` equal to `paired`, `refused`, `expired` or `stopped`.

#### Scenario: A device that connects
- **GIVEN** a test that reads the metrics of a server with the paired device `laptop`
- **WHEN** `laptop` connects, and a device that is not paired tries to connect
- **THEN** `mu.devices.connected` is 1
- **AND** `mu.device.handshakes` is 1 for `accepted` and 1 for `refused`

#### Scenario: A pairing that is refused
- **GIVEN** a test that reads the metrics of a server
- **WHEN** a device brings the token, and the owner answers no
- **THEN** `mu.pairings` is 1 for `refused`

### Requirement: The warnings of refusals have a limit
A window of one minute SHALL start at a refusal with no open window. The server SHALL write at most 10 warnings about refused calls in one window. Each further refusal in the window SHALL write no line. The first warning of the next window SHALL hold the number of the refusals that wrote no line. Refused handshakes SHALL have windows of their own. The limit SHALL NOT change the spans and the counts.

#### Scenario: Many refused calls
- **GIVEN** a test with a clock of its own that reads the log of an API whose caller has the scope `read`
- **WHEN** the client calls `Send` 15 times, then 5 times after 6 seconds and 5 times after 59 seconds, and then one time after 61 seconds
- **THEN** the log holds 11 warnings, and the last one holds the number 15
- **AND** the test reads 26 spans named `mu.v1.PlayService/Send`

### Requirement: Metrics of the presence
The server SHALL export the gauge `mu.presence.attached`, the number of the attached clients, and the sum `mu.presence.reports`, the number of the reports that it took. Neither SHALL have an attribute.

#### Scenario: Two clients
- **GIVEN** a test that reads the metrics of a server
- **WHEN** two clients of one device each send two reports, and one of them ends its call
- **THEN** `mu.presence.attached` is 1, and `mu.presence.reports` is 4

### Requirement: The span of a report ends early
The span of `ReportPresence` SHALL end when the server took the first report, and not with the call. IF the first report is bad, THEN the span SHALL have the status `error`. A later report SHALL make no span.

#### Scenario: A client that stays
- **GIVEN** a server that exports to a fake collector
- **WHEN** a client sends a first report, calls `Send` for `alpha/aria`, and keeps its call open until the server gets SIGTERM
- **THEN** the span named `mu.v1.PlayService/ReportPresence` ends before the span named `mu.v1.PlayService/Send` starts

#### Scenario: Three reports
- **GIVEN** a server that exports to a fake collector
- **WHEN** a client sends three reports in one call, and the server gets SIGTERM
- **THEN** the collector got one span named `mu.v1.PlayService/ReportPresence`, with no error

#### Scenario: A bad first report
- **GIVEN** a server that exports to a fake collector
- **WHEN** a client on the Unix socket sends a first report with no value for its current world, and the server gets SIGTERM
- **THEN** the span of `ReportPresence` has the status `error` and `rpc.connect_rpc.error_code` equal to `invalid_argument`

### Requirement: The telemetry holds no presence
No span, metric or log line of the presence SHALL hold a read position, a current world, a time of the last use, the name of the host, or the name of a surface. For a paired device, `mu.device` of the span is the only trace.

#### Scenario: A report in the export
- **GIVEN** a server that exports to a fake collector, with its log at the level `debug`, and a journal with 4711 events
- **WHEN** a client on the host, which is a device with the name `quiet-otter` and runs the surface `amber-den`, reports the position 4711 and a current world, another client reads it from `WatchPresence`, and the server stops
- **THEN** no name, no value and no log line of the export holds `quiet-otter`, `amber-den`, or `4711` as a whole number
- **AND** the span of `ReportPresence` has no `mu.world.name` and no `mu.world.id`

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
- **GIVEN** a collector, and a server that lists no world with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** a client calls `Connect` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** the span of the call has `mu.world.id` equal to `01JG3ZK0A1B2C3D4E5F6G7H8J9` and no `mu.world.name`

### Requirement: The span of a call carries the id of its request
The span of a call other than `ReportPresence` whose request holds the id of a world SHALL carry that id in `mu.world.id`. The span of `ReportPresence` SHALL carry no id and no name of a world. IF the server lists no world for the id, THEN the span SHALL carry no `mu.world.name`. The span of a call whose request breaks a rule of the schema SHALL carry no `mu.world.id`. The span of a remove, a rename and a password call SHALL carry the id of the world that the store worked on.

#### Scenario: The id on the span of a remove
- **GIVEN** a collector, and a server serves `<dir>/conf` with the world `alpha/bryn`
- **WHEN** a client calls `RemoveWorld` for the id of `alpha/bryn`
- **THEN** the span named `mu.v1.WorldService/RemoveWorld` has `mu.world.name` equal to `alpha/bryn`, and `mu.world.id` equal to the id that `ListWorlds` gave for `alpha/bryn` before

#### Scenario: The id on the span of a rename
- **GIVEN** a collector, and a server serves `<dir>/conf` with the disconnected world `alpha/aria`
- **WHEN** a client calls `RenameWorld` for the id of `alpha/aria` with the new name `alpha/bryn`
- **THEN** the span named `mu.v1.WorldService/RenameWorld` has `mu.world.id` equal to the field `id` of `alpha/bryn` in `ListWorlds`

#### Scenario: The id on the span of a password call
- **GIVEN** a collector, and a server with the Keychain in memory and the world `alpha/aria` that an add gave a password
- **WHEN** a client calls `SetWorldPassword` for the id of `alpha/aria`, and then `GetSecretStore` with the choice of that id
- **THEN** the span named `mu.v1.SecretService/SetWorldPassword` and the span named `mu.v1.SecretService/GetSecretStore` each have `mu.world.id` equal to the id of `alpha/aria`

#### Scenario: A text that is no id
- **GIVEN** a collector, and a server with the fake world `alpha/aria`
- **WHEN** a client calls `Connect` with `alpha/aria` in `world_id`
- **THEN** the span of the call has `rpc.connect_rpc.error_code` equal to `invalid_argument`, no `mu.world.id` and no `mu.world.name`
