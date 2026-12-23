# Spec Delta

## ADDED Requirements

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

### Requirement: The telemetry holds no presence
No span, metric or log line of the presence SHALL hold a read position, a current world, a time of the last use, or the device name of a client on the host. For a paired device, `mu.device` of the span is the only trace.

#### Scenario: A report in the export
- **GIVEN** a server that exports to a fake collector, with its log at the level `debug`
- **WHEN** a client on the Unix socket with the device name `quiet-otter` reports the current world `alpha/aria` and the position 4711, and the server stops
- **THEN** no byte of the export and of the log holds `quiet-otter` or `4711`
- **AND** the span of `ReportPresence` has no `mu.world`
