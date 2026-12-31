# Proposal

## Why

The decision "Surfaces" says that a device has an id that never changes and a name that a person can change. Today a device has only a name or a key, and each device name on the host counts as a device of its own. So no verb can rename a device, and the surfaces of issue #751 have nothing to point to.

This change is tracked by issue #906. Issue #751 follows it directly.

## What Changes

- Each device gets an id from the server, a ULID that never changes. The device file, the presence file and the API name a device by it.
- The host of the server is one device. Each client on the server socket is a client of that device. The server knows a paired device from its key. So no client says which device it is.
- **BREAKING**: `mu client --device` and the variable `MU_DEVICE` go. `mu join --device` stays, for the name at the pairing. `mu config show --device` stays, for the device to look at.
- The name of a device is in one place, the device file. No two devices have the same name, the host included.
- **BREAKING**: the settings of a device are in `clients/devices/<id>.toml`. A rename changes no file. A file with the name of a device stays in place, and a notice names its new path.
- New verbs: `mu device show`, `mu device rename` and `mu device edit`. `mu device list` gets the flag `--json`.
- **BREAKING**: `mu device forget` goes, because old host names no longer make devices.
- A paired device with the scope `owner` can list, show, rename, edit and revoke devices. Only the host can pair a device.
- `mu device revoke` also deletes the settings of the device. A device cannot revoke itself.
- The device file and the presence file each move to a new format with a migration. The presence file keeps the read positions of the person, and it drops the old records of the devices.

## Not in this change

- The id, the name, the settings and the presence record of a surface. Issue #751 holds them. Until then, all clients on the host share the settings and the layout of the host.
- `mu device get`, `set` and `unset`. Issue #1162 holds them.
- The management of devices in the client. Issue #1163 holds it.
- Pairing in the client, and a new key for a device that exists. Issue #1164 holds both.
- A second factor. Issue #1165 holds it.
- A command that takes an id. A person types a name.

## Choices that the owner notices

- Two terminals on the host share one layout until #751. The advice to start a second client with `--device side` goes from the guide Layouts.
- The host becomes a device when a client first runs on it, or when a verb such as `mu layout use` first writes its settings. Its first name is the host name. If a paired device has that name, the host gets the name with `-2`, or the next free number.
- A later change of the host name of the machine does not change the name of the device.
- A pairing and a rename refuse a name that another device has.
- A device that pairs again with the same key keeps its id. With a new key, it is a new device with no settings.
- A rename works while a client of the device runs. No connection closes, and the client gets the new name at once. A layout that has the old name in its own name keeps it.
- `mu device edit <name>` gets the settings from the server and opens them in the editor of the person. The server checks them before it writes. If the settings changed in the meantime, it refuses the save.
- `mu device revoke` now asks one question first, and it says there that it deletes the settings. `--yes` skips the question.
- `mu pair --device <name>` stays, and it sets the name of the host. The link gives that name as the name of the server.
- `mu device edit` uses the editor of `VISUAL`, then of `EDITOR`, then `vi`. It keeps the text of the person in a file if the server refuses it.
- `mu device revoke` refuses the host and the device that it runs on.
- `mu device edit` and `mu device revoke` act on the device that had the name when the verb started, also if a rename comes before the verb ends.
- `mu config show` with no `--device` shows the settings of the device of the caller. With a name that no device has, it prints the shared settings and says on stderr that no device has the name.
- A message about the settings of a device names the device beside the file.
- `mu layout use` changes the device of the caller.
- The id of a device shows only in `--json` output, in the path of its settings and in a backup.
- After the first start of the new build, a device shows no last use and no current world until a client of it reports.
- If the server cannot read the device file, a client on the host gets the shared settings, and the server logs one warning.
- A settings file from before this change, such as `clients/devices/desk.toml`, stays in place, and the server does not use it. A notice names it. If a device has that name, the notice also names the new path. The person moves the file one time and runs `mu config reload`. `mu migrate` does not move it, which is an exception that the owner accepted on 2026-12-30.
- A client that reaches the server through a forwarded socket counts as the host.
- A stolen device with the scope `owner` can revoke the other devices. A shell on the host pairs them again.
- Untested items: the words of the pages. A read checks them, and no test does.

## Where the change differs from the convention of the field

- A tool such as Tailscale or Syncthing also shows the machine itself as a device. mu does so only after a client ran there, so that a server in a container lists no device that nobody uses.
- A configuration directory usually holds names that a person can read. Here the file of a device has its id, so that the name is in one place and a rename keeps nothing in step. `mu device edit` finds the file.

## Documentation pages

- Glossary: the entries "device", "host" and "attached".
- Decision pages: Surfaces, IDs and names, Presence, Device pairing, API access, Configuration ownership and Command names.
- Guides: Devices, Layouts and Client.
- Contributing page: Stored data.
- Architecture page: Server and clients.

The change adds no client command, and no word to the dictionary of the commands in code.

## Capabilities

### New Capabilities

- `device-management`: the id and the name of a device, the host as a device, and the verbs `list`, `show`, `rename`, `edit` and `revoke`.

### Modified Capabilities

- `client-bootstrap`: a client gives no device name.
- `config-store`: the settings of a device by its id, and the calls that take the device from the connection.
- `device-pairing`: unique names with the host, the new format of the device file, and the revoke.
- `device-presence`: the record of a device by its id, the new format, and no `mu device forget`.
- `api-access`: the calls that a paired device with the scope `owner` can make.
- `client-config`, `client-layout`, `client-notices`, `client-statusline`, `client-theme`, `layout-editing`, `world-rename`, `installation-doctor`, `data-migration`: each scenario that names the settings file of a device by the name of the device.
- `client-model`, `telemetry`, `terminal-client`: each requirement that names a device by the name that a client sends.
- `server-process`: `mu device` also works on a joined server.

## Impact

- Code: `mu-server` (devices, presence, access, store, service), `mu-cli` (bootstrap, client, `device_verb`, `config_verb`, `layout_verb`), `mu-client`, `mu-model`, `mu-config` and `mu-proto`.
- API: the requests for the configuration, the layouts and the presence lose the device name. `Device` and `PresenceRecord` get an id. New calls rename a device, and read and save its settings. `ForgetDevices` goes. A client and a server of two builds around this change do not work together for these calls.
- Stored data: the device file from format 1 to 2, the presence file from format 2 to 3. The settings file of a device has a new path.
- Dependencies: none.
- Other lanes: the terminal client lane also changes `client-layout` and `layout-editing`. No open pull request changes them on 2026-12-30.
