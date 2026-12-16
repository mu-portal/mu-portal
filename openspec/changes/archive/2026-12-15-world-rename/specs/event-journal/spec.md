# Spec Delta

## ADDED Requirements

### Requirement: Each world of the file has a world key
Each world with an event in a journal file SHALL have a world key, a ULID. The journal SHALL make the key at the first event of that world. The file SHALL hold the key and the current id of each world, and no two worlds SHALL have the same id. Each event SHALL store the key of its world. The key of a world SHALL never change.

#### Scenario: The keys of two worlds
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded events for the fake worlds `alpha/aria` and `beta/bryn`, and then stopped
- **WHEN** a test reads each world and each event from `<dir>/j.db`
- **THEN** the file holds one key of 16 bytes for `alpha/aria` and another for `beta/bryn`
- **AND** each event of `alpha/aria` stores the key of `alpha/aria`

#### Scenario: A key outlives a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and then stopped
- **WHEN** a new server starts on the same file, records event 6 for `alpha/aria`, and stops
- **THEN** event 6 stores the same world key as event 1

### Requirement: The journal gives the history of a world a new id
WHEN a caller renames the world `<old>` to `<new>`, the journal SHALL give each event of `<old>` under the id `<new>`. The rename SHALL change no event. An event that the journal later records for the id `<old>` SHALL belong to another world. IF the journal holds an event under the id `<new>`, THEN the rename SHALL fail and change nothing. A rename of a world with no event SHALL succeed. The file journal and the memory journal SHALL both follow these rules.

#### Scenario: A read under the new id
- **GIVEN** a journal that recorded `a1` for `alpha/aria` and `b1` for `beta/bryn`
- **WHEN** a caller renames `alpha/aria` to `gamma/gil`, and reads the events of `gamma/gil` from sequence 1
- **THEN** the read gives `a1` with the sequence number 1 and the world `gamma/gil`
- **AND** a read of the events of `alpha/aria` gives no event, and a read of every world gives `a1` and `b1` in that order

#### Scenario: The old id starts again
- **GIVEN** a journal that recorded `a1` for `alpha/aria`, and a caller renamed `alpha/aria` to `gamma/gil`
- **WHEN** the journal records `a2` for `alpha/aria`
- **THEN** a read of the events of `alpha/aria` gives only `a2`, and a read of the events of `gamma/gil` gives only `a1`

#### Scenario: An id with events is refused
- **GIVEN** a journal that recorded `a1` for `alpha/aria` and `b1` for `beta/bryn`
- **WHEN** a caller renames `alpha/aria` to `beta/bryn`
- **THEN** the rename fails, and a read of the events of `alpha/aria` gives `a1`

#### Scenario: An id with events is refused for a world with no event
- **GIVEN** a journal that recorded `b1` for `beta/bryn`
- **WHEN** a caller renames `alpha/aria` to `beta/bryn`
- **THEN** the rename fails, and a read of the events of `beta/bryn` gives only `b1`

#### Scenario: An append under the new id
- **GIVEN** a journal that recorded `a1` for `alpha/aria`, and a caller renamed `alpha/aria` to `gamma/gil`
- **WHEN** the journal records `a2` for `gamma/gil`
- **THEN** a read of the events of `gamma/gil` gives `a1` and `a2` in that order

#### Scenario: A world with no event
- **GIVEN** a journal that recorded `b1` for `beta/bryn`
- **WHEN** a caller renames `alpha/aria` to `gamma/gil`
- **THEN** the rename succeeds, and a read of every world gives only `b1`

#### Scenario: A rename outlives a reopen
- **GIVEN** a file journal that recorded `a1` for `alpha/aria`, and a caller renamed `alpha/aria` to `gamma/gil`
- **WHEN** the journal closes and opens the same file again
- **THEN** the open passes the check of the chain, and a read of the events of `gamma/gil` gives `a1`

#### Scenario: A rename changes no hash
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded events 1 to 5 for `alpha/aria`, and a test read each hash from the file
- **WHEN** the user renames `alpha/aria` to `beta/bryn`, and the server stops
- **THEN** the file holds the same hash for each of the events 1 to 5

## MODIFIED Requirements

### Requirement: Each event of the file is chained by a hash
Each event in a journal file SHALL carry a SHA3-512 hash. The hash of event n SHALL cover the hash of event n-1 and each field of event n. For the world of the event, the hash SHALL cover the 16 bytes of the world key, and not the world id. The hash before the first event SHALL be the SHA3-512 hash of three parts. The parts are the text `mu-journal-v2`, a zero byte and the 16 bytes of the journal id. The decision page for the journal storage states the encoding.

#### Scenario: A test recomputes the chain
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and then stopped
- **WHEN** a test reads the journal id and each event from `<dir>/j.db`
- **AND** the test computes each hash from the journal id, the world key and the fields
- **THEN** each hash that the test computes equals the hash that the file holds for that event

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

#### Scenario: A later format fails the check
- **GIVEN** `<dir>/j.db` is a journal file of the format 2, and a test set its format to 3
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** stderr contains `<dir>/j.db` and `format 3`, and the exit status is 1
