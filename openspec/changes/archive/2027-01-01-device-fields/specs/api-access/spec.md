# Spec Delta

## MODIFIED Requirements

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
