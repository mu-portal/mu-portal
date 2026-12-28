# Spec Delta

## MODIFIED Requirements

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

### Requirement: The telemetry holds no presence
No span, metric or log line of the presence SHALL hold a read position, a current world, a time of the last use, or the device name of a client on the host. For a paired device, `mu.device` of the span is the only trace.

#### Scenario: A report in the export
- **GIVEN** a server that exports to a fake collector, with its log at the level `debug`, and a journal with 4711 events
- **WHEN** a client on the Unix socket with the device name `quiet-otter` reports the position 4711 and a current world, another client reads it from `WatchPresence`, and the server stops
- **THEN** no name, no value and no log line of the export holds `quiet-otter`, or `4711` as a whole number
- **AND** the span of `ReportPresence` has no `mu.world.name` and no `mu.world.id`

## ADDED Requirements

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
