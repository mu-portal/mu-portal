## ADDED Requirements

### Requirement: The span of a search carries its counts
The span of the call `SearchLines` SHALL carry `mu.search.examined`, the count of the lines that the call examined, and `mu.search.matches`, the count of the lines of its reply, as numbers. It SHALL carry `mu.search.indexed`, which is true when the index of the journal file gave the lines to examine. The span SHALL NOT carry the query.

#### Scenario: The span of a search
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` exports to a fake collector, and a client called `Send` for `alpha/aria` with the text `say marker-5`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `marker-5`, and the server gets SIGTERM
- **THEN** the collector got a span named `mu.v1.PortalService/SearchLines` with `mu.world` equal to `alpha/aria`
- **AND** that span has `mu.search.matches` equal to 1 and `mu.search.indexed` equal to true

#### Scenario: A search with a short word
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` exports to a fake collector
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `ox`, and the server gets SIGTERM
- **THEN** the span named `mu.v1.PortalService/SearchLines` has `mu.search.indexed` equal to false

## MODIFIED Requirements

### Requirement: No password and no line text in the telemetry
No span, attribute, event, metric, resource or log line SHALL hold the password of a world, the text of a line or the text of a query. The server SHALL put only ids, names, numbers and states in the telemetry.

#### Scenario: The password stays out
- **GIVEN** a fake collector that `server.toml` names, and the fake world `alpha/aria` reads its password `s3cret-pw` from `ALPHA_PW`
- **WHEN** the world logs in, a client calls `Send` for `alpha/aria` with the text `say s3cret-pw`, and the server gets SIGTERM
- **THEN** no byte sequence of any request that the collector got holds `s3cret-pw`
- **AND** no line of stderr holds `s3cret-pw`

#### Scenario: The line text stays out
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `Send` for `alpha/aria` with the text `say marker-7f3a`, and the server gets SIGTERM
- **THEN** no byte sequence of any request that the collector got holds `marker-7f3a`

#### Scenario: The query stays out
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `marker-9c2e`, and the server gets SIGTERM
- **THEN** no byte sequence of any request that the collector got holds `marker-9c2e`
- **AND** no line of stderr holds `marker-9c2e`

#### Scenario: The query of a refused search stays out
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `SearchLines` for `alpha/aria` with a query of `marker-9c2e` and then 1020 letters `a`, and the server gets SIGTERM
- **THEN** the call fails with `invalid_argument`
- **AND** no byte sequence of any request that the collector got holds `marker-9c2e`, and no line of stderr holds it

### Requirement: A span for a migration of the journal
WHEN the server moves a journal file to a new format, it SHALL make one span named `journal.migration`. The span SHALL carry `mu.journal.format.from` and `mu.journal.format.to`, as numbers. The span of a migration that fails SHALL have the status `error`. The span SHALL NOT carry the path of the file or the text of an event.

#### Scenario: The span of a migration
- **GIVEN** `<dir>/j.db` is a journal file of the format 1, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 1 and `mu.journal.format.to` equal to 3

#### Scenario: The span of a move from the format 2
- **GIVEN** `<dir>/j.db` is a journal file of the format 2, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got one span named `journal.migration` with `mu.journal.format.from` equal to 2 and `mu.journal.format.to` equal to 3

#### Scenario: No span for a current file
- **GIVEN** `<dir>/j.db` is a journal file of the format 3, and a fake collector listens
- **WHEN** a server that exports to the collector starts with `--journal-file <dir>/j.db`, and gets SIGTERM
- **THEN** the collector got no span named `journal.migration`
