## MODIFIED Requirements

### Requirement: A search reads one world or each world
A request that names a world SHALL get only the lines of that world. A request that names no world SHALL get the lines of each world of the journal. IF the server has no world with the name of the request, THEN the call SHALL fail with `not_found`.

#### Scenario: One world
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`, and the game of `beta/bryn` sent the line `two dragons`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `dragon`
- **THEN** the reply holds the line `a dragon` and no other line

#### Scenario: Each world
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`, and then the game of `beta/bryn` sent the line `two dragons`
- **WHEN** a client calls `SearchLines` with no world and the query `dragon`
- **THEN** the reply holds the event `two dragons` with the world `beta/bryn`, and then the event `a dragon` with the world `alpha/aria`

#### Scenario: An unknown world
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `zeta/zed`
- **THEN** the call fails with `not_found`
