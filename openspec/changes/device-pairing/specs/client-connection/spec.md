# Spec Delta

## ADDED Requirements

### Requirement: A device that the server does not accept stops its tries
IF an open of a transport says that the server does not accept this client, or that the server is another one, THEN `mu-client` SHALL open no further stream to that server for any call. Each open call, each later call and the event stream SHALL end with that error. The event stream SHALL report it one time and then end.

#### Scenario: A refused open
- **GIVEN** a transport of a test that says at each open that the server does not accept the client, and that counts its opens
- **WHEN** the client lists the worlds two times
- **THEN** both calls end with the error of a client that is not accepted, and the count of the opens is 1

#### Scenario: A stream that is refused after a loss
- **GIVEN** a client that reads the event stream over a transport of a test
- **WHEN** the stream is cut, and the next open says that the server does not accept the client
- **THEN** the stream reports the loss, then reports one time that the client is not accepted, and then ends
- **AND** the transport counts no further open

## MODIFIED Requirements

### Requirement: An error names its kind
The error of a call SHALL be a refusal of what the user asked, a failed call, no answer in time, or a client that is not accepted. The codes `not_found`, `failed_precondition`, `invalid_argument`, `out_of_range`, `already_exists` and `permission_denied` SHALL be refusals, and each other code a failed call. Their text SHALL be `<code>: <message>`. IF the answer to a save of a layout holds a conflict, THEN the error SHALL be that conflict, with the version of an existing file and only the message.

#### Scenario: A code of a refusal
- **WHEN** the server answers a call with the code `not_found`, `failed_precondition`, `invalid_argument`, `out_of_range`, `already_exists` or `permission_denied`, and the answer holds no conflict of a layout
- **THEN** the error is a refusal, and it holds that code

#### Scenario: A code of a failed call
- **WHEN** the server answers a call with the code `unavailable`, `internal`, `unknown` or `unauthenticated`
- **THEN** the error is a failed call, and it holds that code

#### Scenario: The text of an error
- **WHEN** the server answers a call with the code `not_found` and the message `no world alpha/zed`
- **THEN** the text of the error is `not_found: no world alpha/zed`

#### Scenario: A version conflict of a save
- **GIVEN** a server with the player layout `mine`
- **WHEN** a client saves `mine` from no file, and then from an older version
- **THEN** each error is a conflict with the version of the file that exists
- **AND** the texts are `a layout named mine exists` and `the layout mine changed first, so nothing is saved`

#### Scenario: A save of a layout that is gone
- **WHEN** the answer to a save holds a conflict with no version
- **THEN** the error is a conflict that says that no file exists

#### Scenario: A client that is not accepted
- **WHEN** the open of the transport says that the server does not accept the client, with the text `run mu pair`
- **THEN** the error of the call is a client that is not accepted, and its text is `run mu pair`

### Requirement: A lost stream names its cause
WHEN the event stream ends, `mu-client` SHALL report the loss one time, with its cause. The cause SHALL be an end by the server with no error, or the error of the stream. `mu-client` SHALL then open the stream again by itself, unless the server does not accept the client. An open that fails, or that the server refuses, SHALL give no second report.

#### Scenario: The connection is cut
- **GIVEN** a client that reads the event stream through a relay
- **WHEN** the relay cuts the connection
- **THEN** the stream reports one loss, and its cause is an error

#### Scenario: The server ends the stream
- **GIVEN** a client that reads the event stream of a server
- **WHEN** the server stops in order
- **THEN** the stream reports one loss, and its cause is an end with no error

#### Scenario: The server stays away
- **GIVEN** the stream reported a loss, and nothing listens on the socket
- **WHEN** three opens of the stream fail
- **THEN** the stream reports no second loss
- **AND** after the server is back, the stream says that it resumed or that it starts again

#### Scenario: The server refuses the stream
- **GIVEN** the stream reported a loss, and the server answers each `Subscribe` with the error `unavailable`
- **WHEN** the server refuses three opens of the stream and takes the fourth
- **THEN** the stream reports no second loss, and the sum `mu.client.stream.losses` is 1
- **AND** after the fourth open, the stream says that it resumed

### Requirement: The configuration fetch tries again
The configuration is stale WHILE the newest store hash differs from the hash of the applied configuration. IF a fetch fails WHILE the configuration is stale, THEN `mu-client` SHALL ask for one fetch after a wait, unless the client is not accepted. WHILE it stays stale, `mu-client` SHALL report only the first failure. The first wait SHALL be 100 milliseconds, and each next wait SHALL be twice the wait before it, to at most 5 seconds. A failure WHILE a wait runs SHALL NOT change the next wait.

#### Scenario: A new hash asks for a fetch
- **GIVEN** the applied configuration has the store hash `h1`
- **WHEN** the store hash `h2` comes
- **THEN** `mu-client` asks for a fetch
- **AND** a store hash `h1` asks for no fetch

#### Scenario: Each failure waits longer
- **GIVEN** the applied configuration has the store hash `h1`, and the store hash `h2` came
- **WHEN** eight fetches fail, each after the wait of the failure before it
- **THEN** the waits are 100, 200, 400, 800, 1600, 3200, 5000 and 5000 milliseconds
- **AND** `mu-client` reports the first failure alone

#### Scenario: An apply starts the waits again
- **GIVEN** three fetches of `h2` failed, and then a fetch gave the configuration of `h2`
- **WHEN** the store hash `h3` comes, and its fetch fails
- **THEN** `mu-client` reports that failure, and the wait is 100 milliseconds

#### Scenario: A failure of an applied hash
- **GIVEN** the applied configuration has the store hash `h1`, and no other hash came
- **WHEN** a fetch fails
- **THEN** `mu-client` reports nothing, and it asks for no wait and no fetch

#### Scenario: The hash goes back to the applied one
- **GIVEN** a fetch of `h2` failed, and its wait runs
- **WHEN** the store hash `h1` of the applied configuration comes, and the wait ends
- **THEN** `mu-client` asks for no fetch
- **AND** a later failure after the store hash `h3` is reported, with a wait of 100 milliseconds

#### Scenario: A reply of an older hash
- **GIVEN** the store hashes `h2` and then `h3` came
- **WHEN** a fetch gives the configuration of `h2`
- **THEN** `mu-client` does not count it as applied, and the newest hash still differs

#### Scenario: One wait at a time
- **GIVEN** a fetch failed, and its wait runs
- **WHEN** a second fetch fails before the wait ends
- **THEN** `mu-client` asks for no second wait

#### Scenario: A failure during a wait does not count
- **GIVEN** a fetch failed, its wait of 100 milliseconds runs, and a second fetch failed before the wait ended
- **WHEN** the wait ends, and the next fetch fails
- **THEN** `mu-client` asks for a wait of 200 milliseconds

#### Scenario: A failure during a wait after an apply
- **GIVEN** a fetch of `h2` failed, its wait runs, and the client then applied the configuration of the store hash `h3`
- **WHEN** the store hash `h4` comes, its fetch fails before the wait ends, the wait ends, and the next fetch fails
- **THEN** `mu-client` reports one failure since the apply

#### Scenario: A client that is not accepted asks for no fetch
- **GIVEN** the applied configuration has the store hash `h1`, and the store hash `h2` came
- **WHEN** the fetch fails because the server does not accept the client
- **THEN** `mu-client` reports the failure, and it asks for no wait and no fetch
