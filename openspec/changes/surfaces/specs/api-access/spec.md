# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The calls about the devices need the scope owner`
- TO: `### Requirement: The calls about the devices and the surfaces need the scope owner`

## MODIFIED Requirements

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

### Requirement: The calls about the devices and the surfaces need the scope owner
The calls of this table SHALL need the scope `owner`. They SHALL work for a caller on the Unix socket and for a paired device.

| Service | Calls |
|---|---|
| `mu.v1.DeviceService` | `ListDevices`, `RenameDevice`, `GetDeviceSettings`, `SaveDeviceSettings`, `RevokeDevice` |
| `mu.v1.SurfaceService` | `ListSurfaces`, `RenameSurface`, `GetSurfaceSettings`, `SaveSurfaceSettings`, `RemoveSurface` |

#### Scenario: A paired device with the scope owner
- **GIVEN** a device that is paired with the scope `owner`
- **WHEN** it makes each call of the table
- **THEN** the server refuses none of them for its scope

#### Scenario: A device with a lower scope
- **GIVEN** a device that is paired with the scope `read`, and one with the scope `play`
- **WHEN** each of them makes each call of the table
- **THEN** the server refuses each of them with the code `permission_denied`
