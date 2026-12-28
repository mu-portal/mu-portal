# Spec Delta

## MODIFIED Requirements

### Requirement: A search reads one world or each world
A request SHALL name its scope: the id of one world, or each world. A request for one world SHALL get only the lines of that world. A request for each world SHALL get the lines of each world of the journal. IF the server lists no world with the id of the request, THEN the call SHALL fail with `not_found`. IF a request names no scope, THEN the call SHALL fail with `invalid_argument`.

#### Scenario: One world
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`, and the game of `beta/bryn` sent the line `two dragons`
- **WHEN** a client calls `SearchLines` for the id of `alpha/aria` with the query `dragon`
- **THEN** the reply holds the line `a dragon` and no other line

#### Scenario: Each world
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`, and then the game of `beta/bryn` sent the line `two dragons`
- **WHEN** a client calls `SearchLines` with the scope of each world and the query `dragon`
- **THEN** the reply holds the event `two dragons` with the world `beta/bryn`, and then the event `a dragon` with the world `alpha/aria`

#### Scenario: An unknown world
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which the server does not list
- **THEN** the call fails with `not_found`

#### Scenario: A request with no scope
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`
- **WHEN** a client calls `SearchLines` with the query `dragon` and no scope, as a client of an older build does
- **THEN** the call fails with `invalid_argument`, and the message contains `scope`
