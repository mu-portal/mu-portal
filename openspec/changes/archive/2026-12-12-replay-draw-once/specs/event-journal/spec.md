# Spec Delta

## MODIFIED Requirements

### Requirement: A client resumes without a gap
A client that loses its stream SHALL subscribe again from the sequence number after the last event it read. The events of both streams together SHALL hold each sequence number that the journal holds, exactly once and in order. A new journal id SHALL tell the client that the journal is a new one. In that case the client SHALL subscribe from sequence 1, and drop its events at the first message of that stream. A new server instance id with the same journal id SHALL NOT reset the client.

#### Scenario: Resume after a cut connection
- **GIVEN** a client reads the stream through a relay
- **WHEN** the relay cuts the connection, the server records two events, and the client resumes
- **THEN** the client reads each sequence number once, in order, with no gap

#### Scenario: Resume after a restart of the server
- **GIVEN** a client read events 1 to 5 from a server with `--journal-kind memory`, and one of them has the text `before`
- **WHEN** the server restarts with `--journal-kind memory`, a test sends `after` to `alpha/aria`, and the client resumes
- **THEN** the first message of the new stream carries a different journal id
- **AND** the first event that the client holds after the reset has the sequence number 1
- **AND** the client holds no event with the text `before`

#### Scenario: Resume after a restart of a server with a journal file
- **GIVEN** a client read events 1 to 5 from a server with `--journal-file <dir>/j.db`, and one of them has the text `before`
- **WHEN** the server restarts with `--journal-file <dir>/j.db`, a test sends `after` to `alpha/aria`, and the client resumes
- **THEN** the client does not reset, and it still holds the event with the text `before`
- **AND** the next event that the client reads has the sequence number 6
- **AND** the client reads the event with the text `after` once, with no gap before it

#### Scenario: Resume after the journal dropped the next number
- **GIVEN** a memory journal with a limit of 4 events, and a client that read events 1 and 2 and then lost its stream
- **WHEN** the journal records events 3 to 7, so it holds events 4 to 7, and the client subscribes again from sequence 3
- **THEN** the first message carries the oldest sequence number 4
- **AND** the client then reads the events 4, 5, 6 and 7, each once and in order

#### Scenario: The journal changes again before the new subscribe
- **GIVEN** a client read the events 1 to 6 of one journal, and lost its stream
- **AND** the first message of its next stream named a second journal with the last sequence number 500
- **WHEN** the client subscribes from sequence 1, and the first message of that stream names a third journal with the last sequence number 2
- **THEN** the client resets one time, to the third journal with the last sequence number 2

#### Scenario: A resume names the last number
- **GIVEN** a client read the events 1 to 6 of a journal, and then lost its stream
- **WHEN** the first message of the next stream names the same journal with the last sequence number 9
- **THEN** the client resumes with the last sequence number 9, and it does not reset
