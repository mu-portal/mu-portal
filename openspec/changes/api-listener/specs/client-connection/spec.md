# Spec Delta

## MODIFIED Requirements

### Requirement: An error names its kind
The error of a call SHALL be a refusal of what the user asked, a failed call, or no answer in time. The codes `not_found`, `failed_precondition`, `invalid_argument`, `out_of_range`, `already_exists` and `permission_denied` SHALL be refusals, and each other code a failed call. The text of both SHALL be `<code>: <message>`. IF the answer to a save of a layout holds a conflict, THEN the error SHALL instead be that conflict, with the version of a file that exists and only the message as text.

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

### Requirement: The client library makes a span for each call
`mu-client` SHALL make one span of the kind client for each call of the API, named `mu.v1.<service>/<method>`. The span SHALL carry `rpc.system` (`connect_rpc`), `rpc.service` and `rpc.method`. A call that names a world SHALL carry `mu.world`. A call that fails SHALL have the status `error` and SHALL carry `rpc.connect_rpc.error_code`. No field SHALL hold the text of a send or the message of an error.

#### Scenario: The span of a send
- **GIVEN** a test that reads the spans of a client, and a server with the fake world `alpha/aria`
- **WHEN** the client sends `one` to `alpha/aria`
- **THEN** the test reads one span named `mu.v1.PlayService/Send` of the kind client, with `mu.world` equal to `alpha/aria`
- **AND** that span has `rpc.system` equal to `connect_rpc`, `rpc.service` equal to `mu.v1.PlayService` and `rpc.method` equal to `Send`

#### Scenario: The span of a refused call
- **GIVEN** a test that reads the spans of a client
- **WHEN** the client calls `Connect` for the unknown world `zeta/zed`
- **THEN** the span named `mu.v1.PlayService/Connect` has the status `error`, and `rpc.connect_rpc.error_code` equal to `not_found`

#### Scenario: The span of a refused stream
- **GIVEN** a test that reads the spans of a client, and a server that keeps its journal in memory
- **WHEN** the client asks for a backup of the journal, and the first message of the stream is the refusal
- **THEN** the span named `mu.v1.ServerService/BackupJournal` has the status `error`, and `rpc.connect_rpc.error_code` equal to `failed_precondition`

#### Scenario: The span of a call with no answer
- **GIVEN** a test that reads the spans of a client with a limit of 200 ms, and a relay that forwards no byte
- **WHEN** the client lists the worlds
- **THEN** the span named `mu.v1.ViewService/ListWorlds` has the status `error`, and `rpc.connect_rpc.error_code` equal to `deadline_exceeded`

#### Scenario: No text in a field
- **GIVEN** a test that reads the spans of a client
- **WHEN** the client sends `secret words` to the unknown world `zeta/zed`, and the server refuses the send
- **THEN** no field of a span holds `secret words`
- **AND** no field of a span holds the message of the refusal
