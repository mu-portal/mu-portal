## MODIFIED Requirements

### Requirement: A span for a migration of the journal
WHEN the server moves a journal file to a new format, it SHALL make one span named `journal.migration`. The span SHALL carry `mu.journal.format.from` and `mu.journal.format.to`, as numbers. The span of a migration that fails SHALL have the status `error`. The span SHALL NOT carry the path of the file or the text of an event.

#### Scenario: The span of a migration
- **GIVEN** `<dir>/j.db` is a journal file of the format 1, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 1 and `mu.journal.format.to` equal to 5

#### Scenario: The span of a move from the format 2
- **GIVEN** `<dir>/j.db` is a journal file of the format 2, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 2 and `mu.journal.format.to` equal to 5

#### Scenario: No span for a current file
- **GIVEN** `<dir>/j.db` is a journal file of the format 5, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got no span named `journal.migration`

#### Scenario: The span of a move from the format 3
- **GIVEN** `<dir>/j.db` is a journal file of the format 3, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 3 and `mu.journal.format.to` equal to 5

#### Scenario: The span of a move from the format 4
- **GIVEN** `<dir>/j.db` is a journal file of the format 4, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 4 and `mu.journal.format.to` equal to 5
