# Spec Delta

## MODIFIED Requirements

### Requirement: A span for a migration of the journal
WHEN the server moves a journal file to a new format, it SHALL make one span named `journal.migration`. The span SHALL carry `mu.journal.format.from` and `mu.journal.format.to`, as numbers. The span of a migration that fails SHALL have the status `error`. The span SHALL NOT carry the path of the file or the text of an event.

#### Scenario: The span of a migration
- **GIVEN** `<dir>/j.db` is a journal file of the format 1, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 1 and `mu.journal.format.to` equal to 4

#### Scenario: The span of a move from the format 2
- **GIVEN** `<dir>/j.db` is a journal file of the format 2, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 2 and `mu.journal.format.to` equal to 4

#### Scenario: No span for a current file
- **GIVEN** `<dir>/j.db` is a journal file of the format 4, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got no span named `journal.migration`

#### Scenario: The span of a move from the format 3
- **GIVEN** `<dir>/j.db` is a journal file of the format 3, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 3 and `mu.journal.format.to` equal to 4

## ADDED Requirements

### Requirement: The metric of the dropped prompts
WHEN the server drops a prompt with no visible text, it SHALL add 1 to the sum `mu.prompts.dropped`, with the attribute `mu.world`. The metric SHALL NOT carry the text of the prompt.

#### Scenario: Two keepalives and one prompt
- **GIVEN** the world `alpha/aria` is connected to a fake game
- **WHEN** the game sends ESC `[0m` and GA two times, and then `HP 10> ` and GA
- **THEN** the server records 2 in `mu.prompts.dropped` for `alpha/aria`
- **AND** it records 1 in `mu.journal.events` for that world with `mu.event.kind` equal to `prompt`

#### Scenario: A world with no keepalive
- **WHEN** the game of a world sends only lines and prompts with visible text
- **THEN** the server records no value of `mu.prompts.dropped` for that world
