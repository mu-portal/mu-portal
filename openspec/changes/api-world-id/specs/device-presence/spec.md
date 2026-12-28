# Spec Delta

## MODIFIED Requirements

### Requirement: The server ignores a position that it cannot use
The server SHALL ignore a position with the id of a world that it does not list, one past the last event of the journal, and one from another journal. It SHALL take each other value of the report, and the call SHALL go on. IF the server does not list the id of the current world of a report, THEN the record SHALL hold no current world.

#### Scenario: A world that another client removed
- **GIVEN** the server has the world `alpha/aria`, and it lists no world with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** a client reports 10 for the stream `main` of the id of `alpha/aria` and of the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** the position of `alpha/aria` is 10, no other position exists, and the call is still open

#### Scenario: An unknown current world
- **GIVEN** the record of `desk` has the current world `alpha/aria`, and the server lists no world with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** `desk` reports the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` as its current world
- **THEN** the record holds no current world, and the call is still open

#### Scenario: The last event
- **GIVEN** the last event of the journal has the number 50
- **WHEN** a client reports 50 for the stream `main` of `alpha/aria`
- **THEN** the position of that stream is 50

#### Scenario: A position past the last event
- **GIVEN** the last event of the journal has the number 50
- **WHEN** a client reports 51 for the stream `main` of `alpha/aria`
- **THEN** no position of that stream exists

#### Scenario: A report about another journal
- **WHEN** a client reports positions with the id of another journal
- **THEN** no position changes, and the device is attached

## ADDED Requirements

### Requirement: A report says what its current world is
Each message of `ReportPresence` SHALL hold the id of the current world, or the value that says that the client has no current world. Each position of a message SHALL hold the id of its world. IF a message holds neither value, or a position holds no id, THEN the call SHALL end with `invalid_argument`, and the server SHALL take no value of that message.

#### Scenario: A report with no current world
- **GIVEN** the record of `desk` has the current world `alpha/aria`
- **WHEN** `desk` reports that it has no current world
- **THEN** the record holds no current world, and the call is still open

#### Scenario: A report that says nothing about its current world
- **GIVEN** the record of `desk` has the current world `alpha/aria`
- **WHEN** `desk` sends a message with neither value, as a client of an older build does
- **THEN** the call ends with `invalid_argument`, and the record still holds the current world `alpha/aria`

#### Scenario: A position with no id
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client reports 10 for the stream `main` in a position that holds the name `alpha/aria` and no id
- **THEN** the call ends with `invalid_argument`, and no position of `alpha/aria` exists
