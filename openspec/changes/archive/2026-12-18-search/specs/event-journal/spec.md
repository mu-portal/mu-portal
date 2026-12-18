## MODIFIED Requirements

### Requirement: The check of a restart reads the journal file
The check mode of a restart SHALL check the directories of the journal file and read the header of the file, with no lock. A file that is no journal of mu SHALL fail the check, and its error SHALL name the file. A journal of a later format SHALL fail in the same way. A journal of an older format SHALL pass. A missing file or a missing directory SHALL pass the check, and the check SHALL NOT create it. The check SHALL NOT change or migrate the file.

#### Scenario: A file that is not a journal fails the check
- **GIVEN** `<dir>/j.db` holds the text `not a journal`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** stderr contains `<dir>/j.db`
- **AND** the exit status is 1
- **AND** `<dir>/j.db` still holds the text `not a journal`

#### Scenario: A missing directory passes the check
- **GIVEN** no directory `<dir>/mu` exists
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/mu/j.db --check`
- **THEN** the exit status is 0
- **AND** no directory `<dir>/mu` exists

#### Scenario: An older format passes the check
- **GIVEN** `<dir>/j.db` is a journal file of the format 1
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` holds the same bytes as before the run, and no file `<dir>/j.db.format-1` exists

#### Scenario: The format 2 passes the check
- **GIVEN** `<dir>/j.db` is a journal file of the format 2
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` holds the same bytes as before the run, and no file `<dir>/j.db.format-2` exists

#### Scenario: A later format fails the check
- **GIVEN** `<dir>/j.db` is a journal file of the format 3, and a test set its format to 4
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** stderr contains `<dir>/j.db` and `format 4`, and the exit status is 1
