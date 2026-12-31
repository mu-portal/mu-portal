## ADDED Requirements

### Requirement: The calls about the devices need the scope owner
The calls of this table SHALL need the scope `owner`. They SHALL work for a caller on the Unix socket and for a paired device.

| Service | Calls |
|---|---|
| `mu.v1.DeviceService` | `ListDevices`, `RenameDevice`, `GetDeviceSettings`, `SaveDeviceSettings`, `RevokeDevice` |

#### Scenario: A paired device with the scope owner
- **GIVEN** a device that is paired with the scope `owner`
- **WHEN** it makes each call of the table
- **THEN** the server refuses none of them for its scope

#### Scenario: A device with a lower scope
- **GIVEN** a device that is paired with the scope `read`, and one with the scope `play`
- **WHEN** each of them makes each call of the table
- **THEN** the server refuses each of them with the code `permission_denied`

## MODIFIED Requirements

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
