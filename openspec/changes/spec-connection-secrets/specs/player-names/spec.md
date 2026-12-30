# Spec Delta

## MODIFIED Requirements

### Requirement: A pattern of the list that is off stays off
A pattern of the list that went off while the server read a reply to `command` SHALL stay off for each later reply, until the world connects again or a reload changes the table `names.who` of the world. Such a reload SHALL turn each pattern of the list on for these replies.

#### Scenario: A pattern stays off
- **GIVEN** a connected world with `names.who.first = '^(a|aa)+\1b'`, which passes the backtrack limit on a line of 100 letters `a`
- **AND** the game answered `/players-refresh` with such a line, so the journal holds one script error that names `names.who.first`
- **WHEN** the user sends `/players-refresh` again more than 10 seconds later, and the game sends such a line again
- **THEN** the journal still holds exactly one script error

#### Scenario: A reload turns a corrected pattern on
- **GIVEN** a connected world with `names.who.first = '^(a|aa)+\1b'`, which is off because it passed the backtrack limit on a line of the game
- **WHEN** a reload sets `names.who.first = '^first$'` with no new connection, the user sends `/players-refresh`, and the game answers with the lines `before`, `first`, `row Bob`, `last` and `after`
- **THEN** the lines `first`, `row Bob` and `last` have the one stream `__player_names`
- **AND** the lines `before` and `after` have the one stream `main`
