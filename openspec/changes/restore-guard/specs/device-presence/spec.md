# Spec Delta

## ADDED Requirements

### Requirement: A report during a restore uses the ids of the restored journal
WHEN a device reports after a restore replaced the journal and before the server read the new ids, the server SHALL take the report after it has them. It SHALL then keep the current world and each position of the report under the id that the restored journal holds.

#### Scenario: A position that arrives before the new ids
- **GIVEN** a restore replaced the journal with one that holds 60 events of `alpha/aria`, and the server did not read the new id of `alpha/aria` yet
- **WHEN** `desk` reports the new journal id, the current world `alpha/aria` and the position 10 of its stream `main`, each with the new id of the world
- **THEN** after the restore, the person has the position 10 for `main` of `alpha/aria`, and the current world of `desk` is `alpha/aria`

#### Scenario: The client of the restore leaves
- **GIVEN** the same restore and the same report, and the client of the restore left after the server replaced the journal
- **WHEN** the server has the new ids
- **THEN** the person has the position 10 for `main` of `alpha/aria`
