# client-connection Specification

## Purpose

The rules of the connection that each client of `mu` follows, which the crate `mu-client` holds. A client is the terminal client, a verb of `mu`, or a later client such as a native app.

## Requirements

### Requirement: The sends of one world go in order
The queue of the sends in `mu-client` SHALL release the sends of one world in the order that the client added them. It SHALL release a send only after the client reported the answer of the send of that world before it. A send that waits for one world SHALL NOT delay a send of another world. The queue SHALL give the count of the sends of a world that wait behind the released send.

#### Scenario: Two sends of one world
- **GIVEN** a queue with no send
- **WHEN** the client adds `one` and then `two` for `alpha/aria`
- **THEN** the queue releases `one` at once, and it does not release `two`
- **WHEN** the client reports that the server took `one`
- **THEN** the queue releases `two`

#### Scenario: Several texts in one add
- **GIVEN** a queue with no send
- **WHEN** the client adds `one`, `two` and `three` for `alpha/aria` in one step
- **THEN** the queue releases `one` alone
- **AND** after each answer that the server took a text, the queue releases the next text, in the order `two` and then `three`

#### Scenario: A send to another world
- **GIVEN** the queue released `before` for `alpha/aria`, and the client reported no answer yet
- **WHEN** the client adds `one` for `beta/bryn`
- **THEN** the queue releases `one` at once

#### Scenario: The count of the sends that wait
- **GIVEN** the client added `one`, `two` and `three` for `alpha/aria`, and it reported no answer yet
- **THEN** the count of the sends that wait for `alpha/aria` is 2
- **WHEN** the client reports that the server took `one`, `two` and `three`
- **THEN** the count is 0, and the queue holds no send of `alpha/aria`

### Requirement: A send has an identity
Each send SHALL have an identity of its own type, and no two sends of one queue SHALL have the same identity. The client SHALL report the answer to a send by the identity of the send, not by its text. An answer for a send that the queue did not release, or that it holds no longer, SHALL change nothing.

#### Scenario: Two sends with the same text
- **GIVEN** the client added `one` and then `one` for `alpha/aria`
- **THEN** the two sends have different identities
- **WHEN** the client reports that the server took the first send
- **THEN** the queue releases the second send

#### Scenario: An answer for a send that waits
- **GIVEN** the queue released `one` for `alpha/aria`, and `two` waits behind it
- **WHEN** the client reports an answer with the identity of `two`
- **THEN** the queue releases nothing, and `one` is still the released send

#### Scenario: A second answer for one send
- **GIVEN** the client reported that the server took `one`, and the queue released `two`
- **WHEN** the client reports once more that the server took `one`
- **THEN** the queue releases nothing, and `two` is still the released send

### Requirement: A refused send returns the sends behind it
WHEN the client reports that the server refused the released send of a world, the queue SHALL release no later send of that world. It SHALL give back the refused send and then each send that waited behind it, in order. It SHALL then hold no send of that world, and it SHALL NOT change the sends of another world.

#### Scenario: A send that the server refuses
- **GIVEN** the client added `one`, `two` and `three` for `alpha/aria`, and the server took `one`
- **WHEN** the client reports that the server refused `two`
- **THEN** the queue gives back `two` and then `three`
- **AND** the queue holds no send of `alpha/aria`

#### Scenario: A refusal leaves another world
- **GIVEN** the queue released `a1` for `alpha/aria` and `b1` for `beta/bryn`, and `b2` waits behind `b1`
- **WHEN** the client reports that the server refused `a1`
- **THEN** the queue gives back `a1` alone
- **AND** after the client reports that the server took `b1`, the queue releases `b2`

#### Scenario: A send after a refusal
- **GIVEN** the server refused `one` for `alpha/aria`
- **WHEN** the client adds `next` for `alpha/aria`
- **THEN** the queue releases `next` at once

### Requirement: A lost stream returns the sends that wait
WHEN the client reports that the event stream ended, the queue SHALL give back each send that waits behind a released send. It SHALL give them by world and in order. A report that the server started again SHALL do the same. Each released send SHALL stay in the queue until the client reports its answer.

#### Scenario: The stream ends while sends wait
- **GIVEN** the client added `one`, `two` and `three` for `alpha/aria` and `b1` for `beta/bryn`, and it reported no answer yet
- **WHEN** the client reports that the event stream ended
- **THEN** the queue gives back `two` and then `three` for `alpha/aria`, and nothing for `beta/bryn`
- **AND** `one` and `b1` are still the released sends

#### Scenario: A refusal after the stream ended
- **GIVEN** the queue gave back `two` and `three` of `alpha/aria` after the event stream ended, and `one` is still the released send
- **WHEN** the client reports that the server refused `one`
- **THEN** the queue gives back `one` alone

#### Scenario: The stream ends with no send that waits
- **GIVEN** the queue released `one` for `alpha/aria`, and no send waits
- **WHEN** the client reports that the event stream ended
- **THEN** the queue gives back nothing

### Requirement: A call has a time limit
IF a call gets no answer within its time limit, THEN `mu-client` SHALL end the call with an error that holds the limit. The default limit SHALL be 30 seconds. A client SHALL be able to set another limit, or no limit, and to put several calls under one limit. A send with no answer within the limit SHALL count as a refused send. The text of the error SHALL give the limit in seconds, or in milliseconds for a limit that is not whole seconds.

#### Scenario: A call that never ends
- **GIVEN** a call with the default limit that never ends
- **WHEN** 30 seconds pass
- **THEN** the call ends with the error `the server gave no answer in 30 s`

#### Scenario: An answer near the limit
- **GIVEN** a call with the default limit
- **WHEN** the answer comes 1 ms before the limit, or 1 ms after it
- **THEN** the call before the limit gives the answer, and the call after it gives the error of the limit

#### Scenario: Several calls under one limit
- **GIVEN** two calls under one limit of 1 second, where the first answers after 600 ms and the second never ends
- **WHEN** 1 second passes after the start of the first call
- **THEN** the two calls end with one error, which holds the limit of 1 second

#### Scenario: A relay that forwards no byte
- **GIVEN** a client with a limit of 200 ms that reaches a server through a relay, and the relay forwards no byte
- **WHEN** the client lists the worlds
- **THEN** the call ends with the error of the limit, and the error holds 200 ms
- **AND** the text of the error is `the server gave no answer in 200 ms`

#### Scenario: The text of a limit
- **WHEN** a test reads the text of the error for the limits 30 s, 1 s, 1500 ms and 999 ms
- **THEN** the texts end with `30 s`, `1 s`, `1500 ms` and `999 ms`

#### Scenario: A send with no answer
- **GIVEN** a client with a limit of 200 ms that reaches a server through a relay, and the relay forwards no byte
- **WHEN** the client sends `one` to `alpha/aria`
- **THEN** the answer of the send is a refusal, and its cause is the error of the limit with 200 ms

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

### Requirement: A refusal shows the message of the server
The reason that a person reads SHALL be the message of the server alone for a refusal with a message. For each other error, the reason SHALL be the whole text of the error. The other errors are a failed call, a refusal with no message and a call with no answer in time.

#### Scenario: A refusal with a message
- **WHEN** the server refuses a call with the code `failed_precondition` and the message `alpha/aria is not connected`
- **THEN** the reason is `alpha/aria is not connected`

#### Scenario: A refusal with no message
- **WHEN** the server refuses a call with the code `not_found` and no message
- **THEN** the reason is `not_found: `

#### Scenario: A failed call
- **WHEN** a call fails with the code `unavailable` and the message `connection refused`
- **THEN** the reason is `unavailable: connection refused`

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

### Requirement: A transport opens a stream of bytes
`mu-client` SHALL reach a server only through a transport. Each open of a transport SHALL give one stream of bytes to its server. The bytes SHALL arrive in the order of the writes, in both directions. IF nothing listens, THEN the open SHALL fail with an error and SHALL NOT wait with no end. After a stream closed, a new open SHALL give a new stream. The Unix socket transport SHALL open the socket file of its path.

#### Scenario: Bytes in both directions
- **GIVEN** a transport, and a peer that listens for it
- **WHEN** a test opens a stream, writes `ping` and then `pong-request`, and the peer writes each chunk back
- **THEN** the test reads `ping` and then `pong-request`, in that order

#### Scenario: Nothing listens
- **GIVEN** a transport whose peer does not listen
- **WHEN** a test opens a stream
- **THEN** the open fails with an error

#### Scenario: An open after a close
- **GIVEN** a transport whose first stream closed
- **WHEN** a test opens a stream again
- **THEN** the open gives a new stream that carries bytes in both directions

#### Scenario: Two streams of one transport
- **GIVEN** a transport, and a peer that listens for it
- **WHEN** a test opens two streams and writes `a` on the first and `b` on the second
- **THEN** the peer reads `a` on one stream and `b` on the other

#### Scenario: A socket path with no file
- **GIVEN** a Unix socket transport whose path names no file
- **WHEN** a test opens a stream
- **THEN** the open fails with an error

#### Scenario: The text of a failed connect
- **GIVEN** a client over a socket path with no file
- **WHEN** the client lists the worlds
- **THEN** the text of the error is the text that the client of today gives for that path, which names the path

#### Scenario: A client over a transport of the caller
- **GIVEN** a server on a Unix socket, and a transport that a test defines, which opens that socket and counts its opens
- **WHEN** a client over that transport lists the worlds
- **THEN** the call gives the worlds of the server, and the count of the opens is 1

### Requirement: The verbs take the client rules from the client library
The source of `mu-cli` SHALL name only one part of `mu-tui`: the run of the terminal client. `mu-cli` SHALL take the time limit of a call, the errors of a call and the configuration fetch from `mu-client`. It SHALL take the clock and the writer of a layout file from `mu-model`.

#### Scenario: A client rule from the terminal client
- **GIVEN** a source text of `mu-cli` that names `mu_tui::timed`
- **WHEN** the source rule check reads the text
- **THEN** it reports the name

#### Scenario: A client rule in a group of imports
- **GIVEN** a source text of `mu-cli` with the line `use mu_tui::{run, timed};`
- **WHEN** the source rule check reads the text
- **THEN** it reports `timed`, and it does not report `run`

#### Scenario: An import of each name
- **GIVEN** a source text of `mu-cli` with the line `use mu_tui::*;`
- **WHEN** the source rule check reads the text
- **THEN** it reports the line

#### Scenario: Another name for the terminal client
- **GIVEN** a source text of `mu-cli` with the line `use mu_tui as tui;`
- **WHEN** the source rule check reads the text
- **THEN** it reports the line

#### Scenario: Another name inside a group
- **GIVEN** a source text of `mu-cli` with the line `use mu_tui::{self as tui};`, and a second text with the line `extern crate mu_tui as tui;`
- **WHEN** the source rule check reads each text
- **THEN** it reports each line

#### Scenario: A part that the verbs can name
- **GIVEN** a source text of `mu-cli` that names `mu_tui::run`
- **WHEN** the source rule check reads the text
- **THEN** it reports nothing

#### Scenario: The writer of a layout file from the terminal client
- **GIVEN** a source text of `mu-cli` that names `mu_tui::layout_file`
- **WHEN** the source rule check reads the text
- **THEN** it reports the name

#### Scenario: The clock from the terminal client
- **GIVEN** a source text of `mu-cli` that names `mu_tui::system_ms`
- **WHEN** the source rule check reads the text
- **THEN** it reports the name

#### Scenario: The source as it is
- **WHEN** the source rule check reads the source of `mu-cli`
- **THEN** it reports nothing

### Requirement: The client library makes a span for each call
`mu-client` SHALL make one span of the kind client for each call of the API, named `mu.v1.<service>/<method>`, but none for `ReportPresence`, a call that stays open. The span SHALL carry `rpc.system` (`connect_rpc`), `rpc.service` and `rpc.method`. A call that names a world that exists SHALL carry `mu.world.id` and `mu.world.name`. A call that fails SHALL have the status `error` and SHALL carry `rpc.connect_rpc.error_code`. No field SHALL hold the text of a send or the message of an error.

#### Scenario: The span of a send
- **GIVEN** a test that reads the spans of a client, and a server with the fake world `alpha/aria`
- **WHEN** the client sends `one` to `alpha/aria`
- **THEN** the test reads one span named `mu.v1.PlayService/Send` of the kind client, with `mu.world.name` equal to `alpha/aria` and `mu.world.id` equal to the id of `alpha/aria`
- **AND** that span has `rpc.system` equal to `connect_rpc`, `rpc.service` equal to `mu.v1.PlayService` and `rpc.method` equal to `Send`

#### Scenario: The span of a refused call
- **GIVEN** a test that reads the spans of a client
- **WHEN** the client calls `Connect` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` with the name `zeta/zed`, and the server does not list that id
- **THEN** the span named `mu.v1.PlayService/Connect` has the status `error`, and `rpc.connect_rpc.error_code` equal to `not_found`

#### Scenario: The span of a refused stream
- **GIVEN** a test that reads the spans of a client, and a server that keeps its journal in memory
- **WHEN** the client asks for a backup of the journal, and the first message of the stream is the refusal
- **THEN** the span named `mu.v1.ServerService/BackupJournal` has the status `error`, and `rpc.connect_rpc.error_code` equal to `failed_precondition`

#### Scenario: The span of a call with no answer
- **GIVEN** a test that reads the spans of a client with a limit of 200 ms, and a relay that forwards no byte
- **WHEN** the client lists the worlds
- **THEN** the span named `mu.v1.ViewService/ListWorlds` has the status `error`, and `rpc.connect_rpc.error_code` equal to `deadline_exceeded`

#### Scenario: A report of the presence makes no client span
- **GIVEN** a test that reads the spans of a client, and a server
- **WHEN** the client reports its presence as `desk`, and then leaves
- **THEN** the test reads no span whose name holds `ReportPresence`
- **AND** the test reads the span of another call of that client

#### Scenario: No text in a field
- **GIVEN** a test that reads the spans of a client
- **WHEN** the client sends `secret words` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which the server does not list, and the server refuses the send
- **THEN** no field of a span holds `secret words`
- **AND** no field of a span holds the message of the refusal

### Requirement: The client library reports the opens and the losses
`mu-client` SHALL make one span named `transport.open` for each open of a transport, with `mu.transport` equal to the name of the transport. A failed open SHALL have the status `error`. WHEN the event stream ends, `mu-client` SHALL add 1 to the sum `mu.client.stream.losses`, with `mu.stream.end` equal to `ended` or `failed`. WHEN a call gets no answer in time, `mu-client` SHALL add 1 to the sum `mu.client.calls.no_answer`, with `rpc.method`.

#### Scenario: The span of an open
- **GIVEN** a test that reads the spans of a client over the Unix socket of a server
- **WHEN** the client lists the worlds
- **THEN** the test reads one span named `transport.open` with `mu.transport` equal to `unix`

#### Scenario: The span of a failed open
- **GIVEN** a test that reads the spans of a client over a socket path with no file
- **WHEN** the client lists the worlds
- **THEN** the span named `transport.open` has the status `error`

#### Scenario: The count of a lost stream
- **GIVEN** a test that reads the metrics of a client, and the client reads the event stream through a relay
- **WHEN** the relay cuts the connection
- **THEN** the sum `mu.client.stream.losses` is 1, with `mu.stream.end` equal to `failed`

#### Scenario: The count of a stream that the server ends
- **GIVEN** a test that reads the metrics of a client that reads the event stream of a server
- **WHEN** the server stops in order, and the stream ends with no error
- **THEN** the sum `mu.client.stream.losses` is 1, with `mu.stream.end` equal to `ended`

#### Scenario: The count of a call with no answer
- **GIVEN** a test that reads the metrics of a client with a limit of 200 ms, and a relay that forwards no byte
- **WHEN** the client lists the worlds
- **THEN** the sum `mu.client.calls.no_answer` is 1, with `rpc.method` equal to `ListWorlds`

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

### Requirement: The id of a world is a type of the client library
`mu-client` SHALL give a type for the id of a world. The type SHALL take only the text of 26 upper-case characters that mu writes for a ULID, and SHALL refuse each other text. Each call of the client library that names a world that exists SHALL take the id as this type.

#### Scenario: The text that mu writes
- **WHEN** a program makes the id from `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** it gets an id whose text is `01JG3ZK0A1B2C3D4E5F6G7H8J9`

#### Scenario: A text in lower case
- **WHEN** a program makes the id from `01jg3zk0a1b2c3d4e5f6g7h8j9`
- **THEN** it gets no id

#### Scenario: A name
- **WHEN** a program makes the id from `alpha/aria`
- **THEN** it gets no id

#### Scenario: An empty text
- **WHEN** a program makes the id from an empty text
- **THEN** it gets no id

#### Scenario: A first character above 7
- **WHEN** a program makes the id from `81JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** it gets no id

#### Scenario: A letter that the alphabet does not have
- **WHEN** a program makes the id from `01JG3ZK0A1B2C3D4E5F6G7H8JU`
- **THEN** it gets no id

### Requirement: The client library finds a listed world by its name
`mu-client` SHALL give one call that reads the list of the worlds and gives the id of the world with exactly a given name, or none.

#### Scenario: A listed name
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a program asks the client library for the world named `alpha/aria`
- **THEN** it gets the id that `ListWorlds` gives for `alpha/aria`

#### Scenario: A name with another case
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a program asks the client library for the world named `alpha/Aria`
- **THEN** it gets none

### Requirement: The client library links no network transport
The crate `mu-client` SHALL depend on no crate of a network transport, such as a TLS library, a tailnet library or iroh. This SHALL hold for a crate that `mu-client` names and for a crate that comes through another crate. A network transport SHALL be a crate of its own that implements the transport of `mu-client`.

#### Scenario: The workspace as it is
- **WHEN** the boundary check reads the workspace
- **THEN** it reports no violation

#### Scenario: The client library links no transport library
- **WHEN** the link check reads the resolved graph of the workspace
- **THEN** `mu-client` links none of `rustls`, `tokio-rustls`, `hyper-rustls`, `native-tls` and `iroh`

### Requirement: A change of the streams is no loss
WHEN the server ends the event stream with a message that names a new version of the streams, `mu-client` SHALL report no loss. It SHALL open the stream again at once, from the first event, and the stream SHALL say that it starts again.

#### Scenario: A rule changes while a client reads
- **GIVEN** a client that read the events 1 to 5 of a server and waits for the next one
- **WHEN** the user adds the rule `beep` with `pattern = 'beeps you'` and `stream = "pages"`, and runs `mu config reload`
- **THEN** the stream reports no loss, the sum `mu.client.stream.losses` stays 0, and the stream says that it starts again
- **AND** the next event that the client reads has the number 1
