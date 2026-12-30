## ADDED Requirements

### Requirement: A snapshot names the drafts that are not saved
A snapshot SHALL name each draft whose last write failed and did not work since. In a client with no file for the drafts, and in one whose file did not open, it SHALL name each draft that holds a text. In each other client, a write that still runs SHALL NOT count as failed. WHEN the named drafts change, the core SHALL give a change that names the part of the drafts.

#### Scenario: A save that fails and then works
- **GIVEN** a file of the drafts that takes no write, and a snapshot that names no draft
- **WHEN** the client saves `one` and the save fails, and then the file takes writes again and the client runs the failed save again
- **THEN** after the failure a change names the drafts, and a new snapshot names the draft of `one`
- **AND** after the second save a change names the drafts, and a new snapshot names no draft

#### Scenario: One of two drafts fails
- **GIVEN** the draft of `one` is saved, and the file of the drafts then takes no write
- **WHEN** the client saves `two` as another draft, and the save fails
- **THEN** the snapshot names the draft of `two`, and does not name the draft of `one`

#### Scenario: A save that runs
- **GIVEN** no write of a draft failed
- **WHEN** the client saves `one`, and the save did not end yet
- **THEN** the snapshot counts 1 save that did not finish, and names no draft

#### Scenario: A client with no file
- **GIVEN** a client that got no place for the file of the drafts
- **WHEN** the client saves `one`, and then saves an empty text for that draft
- **THEN** after the first call a snapshot names the draft of `one`, and after the second one it names no draft

#### Scenario: A file that does not open
- **GIVEN** a file of the drafts that does not open, and the client showed the warning
- **WHEN** the client saves `one`, and then saves an empty text for that draft
- **THEN** after the first call a snapshot names the draft of `one`, also while that save runs, and after the end of the second one it names no draft
