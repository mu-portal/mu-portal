# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
