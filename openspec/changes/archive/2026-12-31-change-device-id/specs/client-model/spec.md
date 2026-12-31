## MODIFIED Requirements

### Requirement: The core reports its presence
The core SHALL report the age of the last use, the current world and each new position. The first report of a call SHALL hold each position that the core has. The core SHALL send at most one report each second. IF only the time of the last use changed, THEN it SHALL wait 10 seconds from the report before. It SHALL send nothing while nothing changes.

#### Scenario: Many lines in one second
- **GIVEN** a core that sent a report
- **WHEN** 100 seen lines come within half a second
- **THEN** the core sends one report with the last position, not earlier than one second after the report before

#### Scenario: Only keys
- **GIVEN** a core that sent a report
- **WHEN** the person presses a key each second for 9 seconds, and no line comes
- **THEN** the core sends no report in these 9 seconds
- **AND** it sends one report with the time of the last key when the report before is 10 seconds old

#### Scenario: Nothing changes
- **GIVEN** a core that sent a report
- **WHEN** no line comes and nobody uses the client for 5 minutes
- **THEN** the core sends no report in these 5 minutes

#### Scenario: A new current world
- **GIVEN** the last report of the core is 2 seconds old
- **WHEN** the user makes `beta/bryn` the current world
- **THEN** the core sends a report with `beta/bryn` at once
