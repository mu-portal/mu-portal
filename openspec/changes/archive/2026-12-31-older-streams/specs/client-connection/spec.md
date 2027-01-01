## ADDED Requirements

### Requirement: A change of the streams is no loss
WHEN the server ends the event stream with a message that names a new version of the streams, `mu-client` SHALL report no loss. It SHALL open the stream again at once, from the first event, and the stream SHALL say that it starts again.

#### Scenario: A rule changes while a client reads
- **GIVEN** a client that read the events 1 to 5 of a server and waits for the next one
- **WHEN** the user adds the rule `beep` with `pattern = 'beeps you'` and `stream = "pages"`, and runs `mu config reload`
- **THEN** the stream reports no loss, the sum `mu.client.stream.losses` stays 0, and the stream says that it starts again
- **AND** the next event that the client reads has the number 1

## MODIFIED Requirements

### Requirement: The event stream starts from a position
A position is the journal, the version of the streams and the number of the last event that a client read. WHERE a client gives a position, the event stream SHALL give the events after that number. IF the server has another journal, THEN the stream SHALL start again from the first event, and it SHALL say so. A journal that holds fewer events than that number, and another version of the streams, SHALL do the same. With no position, the stream SHALL start from the first event.

#### Scenario: A position in the journal of the server
- **GIVEN** a server whose journal holds the events 1 to 5, and a client that kept the position of event 3 of that journal
- **WHEN** the client opens the event stream from that position
- **THEN** the stream says that it resumed, and its first event has the number 4

#### Scenario: A position of another journal
- **GIVEN** a server with a new journal, and a client that kept the position of event 3 of an older journal
- **WHEN** the client opens the event stream from that position
- **THEN** the stream says that it starts again, and it names the journal of the server
- **AND** its first event has the number 1

#### Scenario: A position past the end of the journal
- **GIVEN** a server whose journal holds the events 1 to 5, and a client with a position of event 9 of that journal
- **WHEN** the client opens the event stream from that position
- **THEN** the stream says that it starts again, and its first event has the number 1

#### Scenario: A position at the largest number
- **GIVEN** a server whose journal holds the events 1 to 5
- **AND** a client with a position of that journal at the largest number of 64 bits
- **WHEN** the client opens the event stream from that position
- **THEN** the stream says that it starts again, and its first event has the number 1

#### Scenario: No position
- **WHEN** a client opens the event stream with no position
- **THEN** the stream says that it starts again, and its first event has the number 1

#### Scenario: A position with another version of the streams
- **GIVEN** a server whose journal holds the events 1 to 5, and a client that kept the position of event 3 of that journal
- **AND** the user then added the rule `beep` with `pattern = 'beeps you'` and `stream = "pages"`, and ran `mu config reload`
- **WHEN** the client opens the event stream from that position
- **THEN** the stream says that it starts again, it names the same journal, and its first event has the number 1
