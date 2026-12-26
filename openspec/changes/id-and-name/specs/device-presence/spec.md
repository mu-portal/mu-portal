## MODIFIED Requirements

### Requirement: A renamed world keeps its positions
WHEN a world gets a new name, the server SHALL move its positions to the new name. The current world of each record SHALL get the new name too, also of a client that is attached. A refused rename SHALL change nothing. WHEN a world is removed, the server SHALL keep its positions.

#### Scenario: A rename
- **GIVEN** the person has the position 10 for the stream `main` of `alpha/aria`
- **WHEN** the user renames `alpha/aria` to `alpha/ann`
- **THEN** the position of the stream `main` of `alpha/ann` is 10, and `alpha/aria` has none

#### Scenario: The current world of two devices
- **GIVEN** `desk` is attached with the current world `alpha/aria`, and `attic` left with the same current world
- **WHEN** the user renames `alpha/aria` to `alpha/ann`
- **THEN** both records have the current world `alpha/ann`, before `desk` sends another report
