---
title: API access
description: Each connection has a caller with one of three scopes, and the server checks the scope before each call of the API.
sidebar:
  order: 37
---

## Decision

Each connection to the server has a caller. The caller has the listener that the connection came through, and one scope: `read`, `play` or `owner`. The server checks the scope before it runs a call. A caller cannot change its scope, because the server reads no header and no field of a request for it.

The server has two listeners. Each caller on the private Unix socket has the scope `owner`, so a local client can make every call. A caller over iroh is a paired device. It has the scope that the server stored for the device at the pairing, by the decision [Device pairing](/decisions/pairing/).

### The scopes

Each scope allows all calls of the scope before it.

| Scope | What it allows |
|---|---|
| `read` | See the worlds, the whole journal, the pictures, the layouts and the client configuration |
| `play` | Send lines, connect and disconnect worlds, run a surface, change layouts, and reload the configuration |
| `owner` | Change the worlds, the secrets, the devices and the surfaces, and control the server and its stored data |

A caller with the scope `read` sees the whole journal, with the lines that the player sent. It also sees the [presence](/decisions/presence/): which devices are attached and which of their surfaces run, when they were used, and their current worlds. It cannot report a presence, so it marks nothing as seen for the player.

### The scope follows from the service

Each service of the API needs one scope, except `SurfaceService`. So the scope of a call follows from its service, and for `SurfaceService` the policy names each call.

| Service | Scope | Its calls |
|---|---|---|
| `ViewService` | `read` | `GetServerStatus`, `Subscribe`, `ListWorlds`, `GetImage`, `SearchLines`, `GetClientConfig`, `WatchConfig`, `ListLayouts`, `DescribeLayout`, `WatchPresence` |
| `PlayService` | `play` | `Send`, `RecordTyped`, `Connect`, `Disconnect`, `RefreshPlayerNames`, `ReloadConfig`, `ReportPresence` |
| `LayoutService` | `play` | `SaveLayout`, `EditLayout`, `UseLayout` |
| `WorldService` | `owner` | `AddWorld`, `RemoveWorld`, `RenameWorld` |
| `SecretService` | `owner` | `GetSecretStore`, `SetWorldPassword`, `SetServerSecret`, `ListServerSecrets`, `RemoveServerSecret`, `CheckSecret` |
| `ServerService` | `owner` | `StopServer`, `RestartServer`, `MigrateConfig`, `BackupJournal`, `RestoreJournal` |
| `DeviceService` | `owner` | `ListDevices`, `RenameDevice`, `GetDeviceSettings`, `SaveDeviceSettings`, `SetDeviceField`, `RevokeDevice` |
| `SurfaceService` | `play` | `OpenSurface` |
| `SurfaceService` | `owner` | `ListSurfaces`, `RenameSurface`, `GetSurfaceSettings`, `SaveSurfaceSettings`, `SetSurfaceField`, `RemoveSurface` |
| `PairingService` | `owner`, and only on the host | `OpenPairing`, `AnswerPairing` |

### Some calls work only on the host

The calls of `PairingService` pair a device. They need the Unix socket, so they work only on the host of the server. A device with the scope `owner` cannot make them, and it gets the text `this works only on the host of the server`. So a stolen device can never add another device.

The other calls about devices and the calls that manage the surfaces need only the scope `owner`, because a server can run where the owner has no shell at hand. `RevokeDevice` refuses the host and the device of the caller.

A device with the scope `owner` can add a world, but it cannot give a [secret reference](/guides/secrets/) for the password. The server sends the secret to the game at the login, and the same call names the address of the game. So a stolen device could else read the secrets of the server. A device gives the password itself. For the same reason, a device cannot add a new game that gets a login from its type or from `global.toml`. It also cannot add or rename a world to a new game that has a character file already.

### Cedar decides

Cedar is a small language for rules about access, with a Rust library that evaluates them. The rules of `mu` are in the file `crates/mu-server/src/access/policy.cedar`, and the build puts them into the binary. The file has one rule for each scope, and one for the calls of the host. That rule asks for the scope `owner` and for the Unix socket. Cedar refuses each call that no rule allows, so a new service is closed until it has a rule.

### What a refused caller gets

The server refuses a call before it reads the body, and it runs no part of the call. The answer has the code `permission_denied` and names both scopes, for example: `this needs the scope play, and this client has the scope read`. The terminal client shows this sentence as a warning.

A call that gives or takes a stream gets one check, at its start. The stream then keeps its scope until it ends.

If a listener gives no caller, the server refuses each call with the code `unauthenticated`.

## Reason

A client on another device comes through another listener, and it does not always need every call. A phone can play with the scope `play`, and an agent can watch with `read`. An API call can stop the server, change a secret or read the whole journal as a backup. So a lost device with a lower scope does less harm.

The listener decides the caller, so a new listener cannot forget the check. No handler asks for a scope, so a new handler cannot forget it either.

With one scope for most services, the table of the scopes is short, and one rule covers a new call of such a service. A new call of `SurfaceService` needs a name of its own in the rules, because its calls do not have one scope.

The next rules can be about a device or a world. Cedar can express them in the same language, and the library checks the rules against a schema in a test.

## Alternatives

| Alternative | Why not |
|---|---|
| Compare two ordered values in Rust | It is smaller, and it gives the same answers today. A rule about a device or a world then needs a new design |
| One service, with a scope for each call | The list of the scopes is then as long as the list of the calls, and a new call can miss its scope |
| A check in each handler | A new handler can forget it |
| A scope in a header or a token | A client can send any header. The identity of a device must come from its connection |

## Cost

- Cedar brings more crates into the server and makes the binary larger.
- The names of the calls on the wire changed with the split into services. A client and a server from different sides of that change do not understand each other.
- The check sees no value of a request. A rule about one world needs a second check after the server reads the body.

## Source

The OpenSpec change `api-listener` built the listener and the check. The OpenSpec change `device-pairing` added the devices, the second listener and the calls of the host. The OpenSpec change `presence` added the calls of the presence. The OpenSpec change `change-device-id` moved the pairing into a service of its own. The OpenSpec change `surfaces` added the calls of the surfaces.
