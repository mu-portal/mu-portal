# Spec Delta

## MODIFIED Requirements

### Requirement: Each running client holds its own drafts
A client SHALL NOT read into an editor, change or remove a draft that another running client holds. The drafts of a client SHALL be free after its process ends, whatever ended it.

#### Scenario: A second client
- **GIVEN** a running client holds the draft `one` of the editor of `alpha/aria`
- **WHEN** the user starts a second client on the same machine with `mu client --surface chat`
- **THEN** the editor of the second client is empty
- **WHEN** the user types `two` in the second client, and both clients quit and one starts again
- **THEN** its editor holds `two`

#### Scenario: The older draft waits
- **GIVEN** the free drafts `one` and, newer, `two` of the editor of `alpha/aria`
- **WHEN** a first client starts with `mu client`, and then a second one with `mu client --surface chat` while the first one runs
- **THEN** the editor of the first client holds `two`, and the editor of the second client holds `one`

#### Scenario: A layout with fewer editors
- **GIVEN** the free drafts `one` of `editor` and `two` of `notes`, both of `alpha/aria`
- **WHEN** a client whose layout has only `editor` starts, and then a client whose layout has both
- **THEN** the editor `notes` of the second client holds `two`
