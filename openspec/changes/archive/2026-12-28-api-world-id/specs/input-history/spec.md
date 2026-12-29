# Spec Delta

## MODIFIED Requirements

### Requirement: RecordTyped refuses a bad request
IF a request of `RecordTyped` holds the id of a world that the server does not list, THEN the call SHALL fail with `not_found`. IF its text is empty, has more than 65,536 bytes, or holds a control character other than LF and tab, THEN the call SHALL fail with `invalid_argument`. A refused call SHALL write no event.

#### Scenario: An unknown world
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `RecordTyped` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which the server does not list, with `look`
- **THEN** the call fails with `not_found`

#### Scenario: An empty text
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with an empty text
- **THEN** the call fails with `invalid_argument`, and the journal holds no new event

#### Scenario: A text at the size limit
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with a text of 65,536 bytes, and then with a text of 65,537 bytes
- **THEN** the first call writes a `typed` event, and the second call fails with `invalid_argument`

#### Scenario: A carriage return
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with `one`, CR and `two`
- **THEN** the call fails with `invalid_argument`

#### Scenario: A tab is kept
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with `a`, a tab and `b`
- **THEN** the journal holds a `typed` event with that text, tab included
