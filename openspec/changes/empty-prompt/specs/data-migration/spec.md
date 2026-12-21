# Spec Delta

## MODIFIED Requirements

### Requirement: mu migrate lists and writes nothing
WHERE the user gives no `--apply`, `mu migrate` SHALL print one line for each pending migration, with the file and the migration, and then a line that holds `nothing written` and `mu migrate --apply`. It SHALL write no file. Its exit status SHALL be 0, also with a pending migration.

#### Scenario: A pending journal migration
- **GIVEN** `<dir>/j.db` is a journal file of the format 1, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stdout holds a line with `<dir>/j.db`, `format 1` and `format 4`, and a line with `nothing written` and `mu migrate --apply`
- **AND** the exit status is 0
- **AND** `<dir>/j.db` holds the same bytes as before the run, and no file `<dir>/j.db.format-1` exists

#### Scenario: Nothing pending
- **GIVEN** `<dir>/j.db` is a journal file of the format 4, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stdout holds `nothing to migrate`, and the exit status is 0

### Requirement: mu migrate --apply runs each pending migration
WHERE the user gives `--apply`, `mu migrate` SHALL run each pending migration of the journal and of the configuration files, and print one line for each migration that ran. The exit status SHALL be 0 for a run where each pending migration ran, and 1 for a run where one failed or was refused.

#### Scenario: A journal of the format 1
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with events 1 to 5, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --apply --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` has the format 4, `<dir>/j.db.format-1` has the format 1, and a server on `<dir>/j.db` gives events 1 to 5

#### Scenario: A journal that does not check
- **GIVEN** a journal file `<dir>/j.db` of the format 1 with events 1 to 5, and a test changed the text of event 3
- **WHEN** the user runs `mu migrate --apply --journal-file <dir>/j.db` with no server
- **THEN** the exit status is 1, and stderr holds `<dir>/j.db` and `event 3`
- **AND** `<dir>/j.db` holds the same bytes as before the run
