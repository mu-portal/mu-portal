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

#### Scenario: The Unix socket
- **WHEN** a caller on the Unix socket calls `ListDevices`
- **THEN** the server does not refuse the call for its scope

### Requirement: A check that fails is an error
IF the policy engine cannot decide a call, or reports an error of a rule, THEN the server SHALL refuse the call with the code `internal` and the message `the server could not check this call`. It SHALL write the error of the engine to its log as an error, and not as a refusal by scope. No handler SHALL run.

#### Scenario: A rule that fails
- **GIVEN** the check with a rule that reads an attribute that no caller has
- **WHEN** a caller with the scope `owner` calls `ListWorlds`
- **THEN** the answer has the code `internal`
- **AND** the log holds one error with the text of the engine, and no warning of a refusal

## MODIFIED Requirements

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
