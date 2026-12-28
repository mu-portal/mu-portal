# Spec Delta

## ADDED Requirements

### Requirement: A snapshot gives the id of each world
A snapshot SHALL hold, for each world, the id that the server gave in its last list of the worlds. IF the server gave no id for a world, THEN the snapshot SHALL give none for it. The core SHALL still name a world by its name in each command and each request.

#### Scenario: The id of a world
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** the client takes a snapshot
- **THEN** the world `alpha/aria` of the snapshot has the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`

#### Scenario: A new list gives another id
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and `alpha/aria` is the current world
- **WHEN** the server sends a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and the client takes a snapshot
- **THEN** the world `alpha/aria` of the snapshot has the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and `alpha/aria` is still the current world

#### Scenario: A server that gives no id
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with an empty field `id`
- **WHEN** the client takes a snapshot
- **THEN** the world `alpha/aria` of the snapshot has no id
