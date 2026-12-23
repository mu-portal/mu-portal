# Spec Delta

## ADDED Requirements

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
| `mu.v1.DeviceService` | `OpenPairing`, `AnswerPairing`, `ListDevices`, `RevokeDevice` |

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
- **WHEN** a caller on the Unix socket calls `ListDevices`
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

## MODIFIED Requirements

### Requirement: A refusal names both scopes
WHEN the scope of a caller is too low for a call that works on its listener, the message of the refusal SHALL be `this needs the scope <needed>, and this client has the scope <held>`. `<needed>` SHALL be the lowest scope that allows the call.

#### Scenario: A send with the scope read
- **WHEN** a caller with the scope `read` calls `Send`
- **THEN** the message is `this needs the scope play, and this client has the scope read`

#### Scenario: A stop with the scope play
- **WHEN** a caller with the scope `play` calls `StopServer`
- **THEN** the message is `this needs the scope owner, and this client has the scope play`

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
