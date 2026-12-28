# Spec Delta

## MODIFIED Requirements

### Requirement: A rename refuses a name that the journal knows
IF the journal holds an event under the name `<new>`, THEN the rename SHALL fail and change nothing. Its error SHALL name `<new>` and say that the journal holds the history of an earlier world with that name. The exit status SHALL be 1. IF the journal holds the name `<new>` for a removed world with no event, THEN the rename SHALL take the name, the renamed world SHALL keep its own id, and the id of the removed world SHALL go.

#### Scenario: The history of a removed world
- **GIVEN** a server with `--journal-file <dir>/j.db`, the world `alpha/bryn` recorded an event, and the user then removed `alpha/bryn`
- **AND** the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `alpha/bryn` and contains `history`, and the exit status is 1
- **AND** `characters/alpha/aria.toml` exists, and a read of the events of `alpha/bryn` gives the event of the removed world

#### Scenario: The name of a removed world with no event
- **GIVEN** a server with `--journal-file <dir>/j.db`, the world `alpha/bryn` recorded no event, and the user then removed `alpha/bryn`
- **AND** the disconnected world `alpha/aria` has the id `<id>` and one event
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** the exit status is 0, and `mu world list --json` gives `alpha/bryn` the id `<id>`
- **AND** a read of the events of `alpha/bryn` gives the event of the renamed world
