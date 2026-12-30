## ADDED Requirements

### Requirement: A snapshot tells that a draft is not saved
A snapshot SHALL tell whether a failed write of a draft is left. It SHALL tell the same for a client with no file for the drafts, while that client holds a text for a draft. A write that still runs SHALL NOT count as failed. WHEN this answer changes, the core SHALL give a change that names the drafts.

#### Scenario: A save that fails and then works
- **GIVEN** a file of the drafts that takes no write, and a snapshot that tells of no unsaved draft
- **WHEN** the client saves `one` and the save fails, and then the file takes writes again and the client runs the failed save again
- **THEN** after the failure a change names the drafts, and a new snapshot tells of an unsaved draft
- **AND** after the second save a change names the drafts, and a new snapshot tells of no unsaved draft

#### Scenario: A save that runs
- **GIVEN** no write of a draft failed
- **WHEN** the client saves `one`, and the save did not end yet
- **THEN** the snapshot counts 1 save that did not finish, and tells of no unsaved draft

#### Scenario: A client with no file
- **GIVEN** a client that got no place for the file of the drafts
- **WHEN** the client saves `one`, and then saves an empty text for that draft
- **THEN** after the first call a snapshot tells of an unsaved draft, and after the second one it tells of none
