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
| `mu.v1.ViewService` | `GetServerStatus`, `Subscribe`, `ListWorlds`, `GetImage`, `SearchLines`, `GetClientConfig`, `WatchConfig`, `ListLayouts`, `DescribeLayout`, `WatchPresence` |

#### Scenario: A caller with the scope read
- **WHEN** a caller with the scope `read` makes each call of the table
- **THEN** the server refuses none of them for its scope

### Requirement: The calls that need the scope play
The calls of this table SHALL need the scope `play` or a higher scope.

| Service | Calls |
|---|---|
| `mu.v1.PlayService` | `Send`, `RecordTyped`, `Connect`, `Disconnect`, `RefreshPlayerNames`, `ReloadConfig`, `ReportPresence` |
| `mu.v1.LayoutService` | `SaveLayout`, `EditLayout`, `UseLayout` |
| `mu.v1.SurfaceService` | `OpenSurface` |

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
The tables of this spec SHALL name each call that the server serves. IF no rule covers the service of a call, THEN the server SHALL refuse the call for each scope with the code `permission_denied`. IF the server does not know the path of a request, THEN it SHALL answer with the code `unimplemented`.

#### Scenario: Each call is in a table
- **WHEN** a test compares the calls that the server serves with the calls of the tables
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
WHEN the scope of a caller is too low for a call that works on its listener, the message of the refusal SHALL be `this needs the scope <needed>, and this client has the scope <held>`. `<needed>` SHALL be the lowest scope that allows the call.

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

### Requirement: A paired device has the scope of its pairing
A caller over iroh SHALL be the paired device whose key the TLS handshake proved, and it SHALL have the scope that the store of the server holds for that device. A header, a field of a request or an iroh key SHALL NOT change the device or the scope.

#### Scenario: Two devices with two scopes
- **GIVEN** the device `laptop` is paired with the scope `play`, and `tablet` with the scope `read`
- **WHEN** each of them calls `Send` for the fake world `alpha/aria`
- **THEN** the server takes the call of `laptop`
- **AND** it refuses the call of `tablet` with the code `permission_denied`

### Requirement: The calls that only the host can make
The calls of this table SHALL work only for a caller on the Unix socket.

| Service | Calls |
|---|---|
| `mu.v1.PairingService` | `OpenPairing`, `AnswerPairing` |

IF a caller over another listener makes one of them, THEN the server SHALL refuse it with the code `permission_denied` and the message `this works only on the host of the server`.

#### Scenario: A device with the scope owner
- **GIVEN** a device that is paired with the scope `owner`
- **WHEN** it makes each call of the table
- **THEN** the server refuses each of them with the message `this works only on the host of the server`

#### Scenario: A device with a lower scope
- **GIVEN** a device that is paired with the scope `read`, and one with the scope `play`
- **WHEN** each of them makes each call of the table
- **THEN** each refusal has the message `this works only on the host of the server`

#### Scenario: The Unix socket
- **WHEN** a caller on the Unix socket calls `OpenPairing`
- **THEN** the server does not refuse the call for its scope

### Requirement: A secret reference comes only from the host
IF a caller over another listener than the Unix socket calls `AddWorld` with a secret reference as the password, THEN the server SHALL refuse the call with the code `permission_denied` and write no file. The message SHALL say that a secret reference works only on the host of the server, and it SHALL NOT hold the reference. The server SHALL still take a typed password from a caller with the scope `owner`.

#### Scenario: A device names a secret of the server
- **GIVEN** a device that is paired with the scope `owner`
- **WHEN** it calls `AddWorld` with the password `env:HOME`
- **THEN** the answer has the code `permission_denied`, and the configuration directory holds no file of the world

#### Scenario: A device gives a password
- **WHEN** the device calls `AddWorld` with a typed password
- **THEN** the server stores the password and adds the world

#### Scenario: The host names a secret of the server
- **WHEN** a caller on the Unix socket calls `AddWorld` with the password `env:HOME`
- **THEN** the server adds the world

### Requirement: A new game of a device inherits no login
IF a caller over another listener than the Unix socket adds a new game, and the type of the game or `global.toml` sets a login, THEN the server SHALL refuse the call with the code `permission_denied` and write no file, also when the call has a typed password. The server SHALL refuse an add and a rename of such a caller in the same way when they make a new game that has another character file already.

#### Scenario: A type holds a login
- **GIVEN** a type file whose table `login` has a name and the secret `env:HOME`
- **WHEN** the device adds a world on a new game of that type, one time with no login and one time with a typed password
- **THEN** each answer has the code `permission_denied`, and the configuration directory holds no game file

#### Scenario: A character file is left in the new game
- **GIVEN** the file `characters/beta/bryn.toml`, and no file `games/beta.toml`
- **WHEN** the device adds the world `beta/aria`, and then renames its world `gamma/aria` to `beta/aria`
- **THEN** each answer has the code `permission_denied`, and there is still no file `games/beta.toml`

#### Scenario: A game that the host added
- **GIVEN** the host added a game of that type
- **WHEN** the device adds a world with no login to that game
- **THEN** the server adds the world

### Requirement: A check that fails is an error
IF the policy engine cannot decide a call, or reports an error of a rule, THEN the server SHALL refuse the call with the code `internal` and the message `the server could not check this call`. It SHALL write the error of the engine to its log as an error, and not as a refusal by scope. No handler SHALL run.

#### Scenario: A rule that fails
- **GIVEN** the check with a rule that reads an attribute that no caller has
- **WHEN** a caller with the scope `owner` calls `ListWorlds`
- **THEN** the answer has the code `internal`
- **AND** the log holds one error with the text of the engine, and no warning of a refusal

### Requirement: The calls about the devices and the surfaces need the scope owner
The calls of this table SHALL need the scope `owner`. They SHALL work for a caller on the Unix socket and for a paired device.

| Service | Calls |
|---|---|
| `mu.v1.DeviceService` | `ListDevices`, `RenameDevice`, `GetDeviceSettings`, `SaveDeviceSettings`, `SetDeviceField`, `RevokeDevice` |
| `mu.v1.SurfaceService` | `ListSurfaces`, `RenameSurface`, `GetSurfaceSettings`, `SaveSurfaceSettings`, `SetSurfaceField`, `RemoveSurface` |

#### Scenario: A paired device with the scope owner
- **GIVEN** a device that is paired with the scope `owner`
- **WHEN** it makes each call of the table
- **THEN** the server refuses none of them for its scope

#### Scenario: A device with a lower scope
- **GIVEN** a device that is paired with the scope `read`, and one with the scope `play`
- **WHEN** each of them makes each call of the table
- **THEN** the server refuses each of them with the code `permission_denied`
