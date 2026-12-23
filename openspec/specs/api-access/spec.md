# api-access Specification

## Purpose

Defines who a caller of the API is, which scope each call of the API needs, and what a caller with a scope that is too low gets.

## Requirements

### Requirement: Each request has a caller with a scope
The server SHALL give each request a caller before a handler runs. A caller SHALL have the listener that its connection came through, and one of the scopes `read`, `play` and `owner`. `play` SHALL allow each call that `read` allows, and `owner` SHALL allow each call that `play` allows. A header or a field of a request SHALL NOT change the caller.

#### Scenario: A higher scope includes the lower one
- **WHEN** a caller with the scope `owner` calls `ListWorlds`, `Send` and `ListServerSecrets`
- **THEN** the server refuses none of these calls for its scope

#### Scenario: A header does not raise the scope
- **GIVEN** a caller with the scope `read`
- **WHEN** it calls `Send` with the headers `authorization: owner` and `mu-scope: owner`
- **THEN** the server refuses the call with the code `permission_denied`

### Requirement: The Unix socket gives the scope owner
A caller on the Unix socket of the server SHALL have the scope `owner`.

#### Scenario: A stop on the Unix socket
- **GIVEN** a server with no live world serves `<dir>/s.sock`
- **WHEN** the user runs `mu server stop --server unix://<dir>/s.sock`
- **THEN** the server stops, and the exit status is 0

### Requirement: The calls that need the scope read
The scope `read` SHALL allow the calls of this table.

| Service | Calls |
|---|---|
| `mu.v1.ViewService` | `GetServerStatus`, `Subscribe`, `ListWorlds`, `GetImage`, `SearchLines`, `GetClientConfig`, `WatchConfig`, `ListLayouts`, `DescribeLayout` |

#### Scenario: A caller with the scope read
- **WHEN** a caller with the scope `read` makes each call of the table
- **THEN** the server refuses none of them for its scope

### Requirement: The calls that need the scope play
The calls of this table SHALL need the scope `play` or a higher scope.

| Service | Calls |
|---|---|
| `mu.v1.PlayService` | `Send`, `RecordTyped`, `Connect`, `Disconnect`, `RefreshPlayerNames`, `ReloadConfig` |
| `mu.v1.LayoutService` | `SaveLayout`, `EditLayout`, `UseLayout` |

#### Scenario: A caller with the scope play
- **WHEN** a caller with the scope `play` makes each call of the table
- **THEN** the server refuses none of them for its scope

#### Scenario: A play call with the scope read
- **WHEN** a caller with the scope `read` makes each call of the table
- **THEN** the server refuses each of them with the code `permission_denied`

### Requirement: The calls that need the scope owner
The calls of this table SHALL need the scope `owner`.

| Service | Calls |
|---|---|
| `mu.v1.WorldService` | `AddWorld`, `RemoveWorld`, `RenameWorld` |
| `mu.v1.SecretService` | `GetSecretStore`, `SetWorldPassword`, `SetServerSecret`, `ListServerSecrets`, `RemoveServerSecret`, `CheckSecret` |
| `mu.v1.ServerService` | `StopServer`, `RestartServer`, `MigrateConfig`, `BackupJournal`, `RestoreJournal` |

#### Scenario: A caller with a lower scope
- **WHEN** a caller with the scope `read`, and then one with the scope `play`, makes each call of the table
- **THEN** the server refuses each of them with the code `permission_denied`

### Requirement: A call with no rule is refused
The three tables of this spec SHALL name each call that the server serves. IF no rule covers the service of a call, THEN the server SHALL refuse the call for each scope with the code `permission_denied`. IF the server does not know the path of a request, THEN it SHALL answer with the code `unimplemented`.

#### Scenario: Each call is in a table
- **WHEN** a test compares the calls that the server serves with the calls of the three tables
- **THEN** the two sets are equal, and each call is in one table

#### Scenario: A service with no rule
- **WHEN** a caller with the scope `owner` makes a call of a service that no rule names
- **THEN** the server refuses the call with the code `permission_denied` and the message `no scope allows this call`

#### Scenario: An unknown path
- **WHEN** a caller with the scope `owner` calls `/mu.v1.PortalService/Send`
- **THEN** the answer has the code `unimplemented`

### Requirement: A request with no caller is refused
IF a request reaches the check with no caller, THEN the server SHALL refuse it with the code `unauthenticated`, and no handler SHALL run.

#### Scenario: A listener that gives no caller
- **GIVEN** the API behind a listener that gives its requests no caller
- **WHEN** a client calls `ListWorlds`
- **THEN** the answer has the code `unauthenticated`

### Requirement: A refusal names both scopes
WHEN the scope of a caller is too low for a call, the message of the refusal SHALL be `this needs the scope <needed>, and this client has the scope <held>`. `<needed>` SHALL be the lowest scope that allows the call.

#### Scenario: A send with the scope read
- **WHEN** a caller with the scope `read` calls `Send`
- **THEN** the message is `this needs the scope play, and this client has the scope read`

#### Scenario: A stop with the scope play
- **WHEN** a caller with the scope `play` calls `StopServer`
- **THEN** the message is `this needs the scope owner, and this client has the scope play`

### Requirement: A refused call has no effect
WHEN the server refuses a call for its scope, it SHALL run no part of the call, and it SHALL answer without a wait for the body of the request.

#### Scenario: A refused stop
- **GIVEN** a caller with the scope `play`
- **WHEN** it calls `StopServer`, and then `ListWorlds`
- **THEN** the server refuses the first call and answers the second one

#### Scenario: A body that never comes
- **GIVEN** a caller with the scope `play`
- **WHEN** it sends the head of a `RestoreJournal` request that announces a body, and sends no body
- **THEN** it gets the refusal

### Requirement: A stream keeps the scope of its start
The server SHALL check the scope of a call that gives a stream once, at the start of the call. The caller of a connection SHALL stay the same for the life of the connection.

#### Scenario: A stream with the scope read
- **GIVEN** a caller with the scope `read` that called `Subscribe` and got the first message
- **WHEN** the journal records a new event
- **THEN** the stream gives that event
