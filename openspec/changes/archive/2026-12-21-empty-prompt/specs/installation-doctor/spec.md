# Spec Delta

## MODIFIED Requirements

### Requirement: The check of the journal reports its migration state
The check `journal` SHALL report the format of the journal file. A current file or a missing one SHALL be `ok`, and a memory journal SHALL be `ok`. A file of an older format SHALL be a `problem` that names `mu migrate --apply`. A file of a later format, or a file that is not a journal, SHALL be a `problem` that names the file and says that no command fixes it.

#### Scenario: A journal of an older format
- **GIVEN** `<dir>/j.db` is a journal file of the format 2, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the line of `journal` holds `problem`, `<dir>/j.db`, `format 2` and `mu migrate --apply`

#### Scenario: A journal of a later format
- **GIVEN** `<dir>/j.db` is a journal file of the format 4, and a test set its format to 5
- **WHEN** the user runs `mu doctor --journal-file <dir>/j.db` with no server
- **THEN** the line of `journal` holds `problem`, `<dir>/j.db` and `format 5`

#### Scenario: A file that is not a journal
- **GIVEN** `<dir>/j.db` holds the text `keep`
- **WHEN** the user runs `mu doctor --journal-file <dir>/j.db` with no server
- **THEN** the line of `journal` holds `problem` and `<dir>/j.db`

#### Scenario: A current journal
- **GIVEN** `<dir>/j.db` is a journal file of the format 4
- **WHEN** the user runs `mu doctor --journal-file <dir>/j.db` with no server
- **THEN** the line of `journal` holds `ok` and `format 4`

#### Scenario: A server with a memory journal
- **GIVEN** a server with the journal kind `memory` serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --server unix://<dir>/s.sock`
- **THEN** the line of `journal` holds `ok` and `memory`

#### Scenario: A memory journal with no server
- **WHEN** the user runs `mu doctor --journal-kind memory` with no server
- **THEN** the line of `journal` holds `ok` and `memory`

### Requirement: mu doctor --fix runs each fix that it can
WHERE the user gives `--fix`, `mu doctor` SHALL run the pending migrations as `mu migrate --apply` does, and SHALL set the mode 0700 on a socket directory that the user owns. It SHALL then run each check again and print the lines of the second run. IF a line of the second run is a `problem`, THEN the exit status SHALL be 1.

#### Scenario: A fix of an old journal
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with events 1 to 5, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu doctor --fix --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` has the format 4, and `<dir>/j.db.format-1` exists

#### Scenario: A fix of an open socket directory
- **GIVEN** the directory `<dir>/run` has the mode 0755, the user owns it, and nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu doctor --fix --server unix://<dir>/run/s.sock`
- **THEN** the mode of `<dir>/run` is 0700, and the line of `socket` holds `ok`

#### Scenario: A problem that no fix solves
- **GIVEN** `<dir>/j.db` holds the text `keep`
- **WHEN** the user runs `mu doctor --fix --journal-file <dir>/j.db` with no server
- **THEN** the exit status is 1, and `<dir>/j.db` holds the text `keep`
