## MODIFIED Requirements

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
No span, metric or log line of the presence SHALL hold a read position, a current world, a time of the last use, or the name of the host. For a paired device, `mu.device` of the span is the only trace.

#### Scenario: A report in the export
- **GIVEN** a server that exports to a fake collector, with its log at the level `debug`, and a journal with 4711 events
- **WHEN** a client on the host, which is a device with the name `quiet-otter`, reports the position 4711 and a current world, another client reads it from `WatchPresence`, and the server stops
- **THEN** no name, no value and no log line of the export holds `quiet-otter`, or `4711` as a whole number
- **AND** the span of `ReportPresence` has no `mu.world.name` and no `mu.world.id`

### Requirement: No key and no link in the telemetry
No span, attribute, event, metric, resource or log line SHALL hold a private key, an iroh key, the link of a pairing, its token, its code, or the network address of a device. The server SHALL name a device by its name, and by its id only in the path of its settings file. The log SHALL hold no line of the iroh library and of its network crates.

#### Scenario: A pairing with an export
- **GIVEN** a server that exports to a fake collector
- **WHEN** `laptop` and `tablet` pair, `laptop` runs `mu config show`, is revoked and runs it again, and the server gets SIGTERM
- **THEN** no byte sequence of any request that the collector got, and no line of stderr of the server, holds the link, its token, the code, a private key or an iroh key of either side in raw bytes, in hex, in base32 or in base64, or the address and port of the device
