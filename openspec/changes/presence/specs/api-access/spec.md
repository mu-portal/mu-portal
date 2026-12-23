# Spec Delta

## MODIFIED Requirements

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

#### Scenario: A caller with the scope play
- **WHEN** a caller with the scope `play` makes each call of the table
- **THEN** the server refuses none of them for its scope

#### Scenario: A play call with the scope read
- **WHEN** a caller with the scope `read` makes each call of the table
- **THEN** the server refuses each of them with the code `permission_denied`

### Requirement: The calls that only the host can make
The calls of this table SHALL work only for a caller on the Unix socket.

| Service | Calls |
|---|---|
| `mu.v1.DeviceService` | `OpenPairing`, `AnswerPairing`, `ListDevices`, `RevokeDevice`, `ForgetDevices` |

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
