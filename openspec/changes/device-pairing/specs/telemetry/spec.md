# Spec Delta

## ADDED Requirements

### Requirement: No key and no link in the telemetry
No span, attribute, event, metric, resource or log line SHALL hold a private key, an iroh key, the link of a pairing, its token, its code, or the network address of a device. The server SHALL name a device only by its name. The log SHALL hold no line of the iroh library and of its network crates.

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

## MODIFIED Requirements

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
- **AND** the span named `mu.v1.PlayService/Send` has no `mu.world`

#### Scenario: An allowed call writes no warning
- **GIVEN** a test that reads the log of an API whose caller has the scope `read`
- **WHEN** the client calls `ListWorlds`
- **THEN** the log holds no warning
