# Spec Delta

## MODIFIED Requirements

### Requirement: The telemetry holds no presence
No span, metric or log line of the presence SHALL hold a read position, a current world, a time of the last use, the name of the host, or the name of a surface. For a paired device, `mu.device` of the span is the only trace.

#### Scenario: A report in the export
- **GIVEN** a server that exports to a fake collector, with its log at the level `debug`, and a journal with 4711 events
- **WHEN** a client on the host, which is a device with the name `quiet-otter` and runs the surface `amber-den`, reports the position 4711 and a current world, another client reads it from `WatchPresence`, and the server stops
- **THEN** no name, no value and no log line of the export holds `quiet-otter`, `amber-den`, or `4711` as a whole number
- **AND** the span of `ReportPresence` has no `mu.world.name` and no `mu.world.id`
