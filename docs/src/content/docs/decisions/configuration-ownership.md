---
title: Configuration ownership
description: The server owns all configuration, the worlds and the client layers too. A client brings only its server URL.
sidebar:
  order: 23
---

## Decision

The server owns all configuration. The configuration store, a part of the server, reads and checks the whole configuration directory. That directory holds the worlds, `server.toml` and the client layers in `clients/`. A client reads no configuration file. It gets its configuration from the server through the API.

### The bootstrap value

A client needs one value before a server answers. This value is the bootstrap value, and it comes only from a flag and the environment:

| Value | Flag | Variable | Default |
|---|---|---|---|
| The server URL | `--server` | `MU_SERVER` | `unix://` and the default socket of `mu server` |

The server URL is `unix://` and an absolute path. Its query holds only connection options. The one option is `connect_wait`, the longest wait in seconds for an answer of the server. An empty variable counts as unset. The guide [The client configuration](/guides/client/) gives the rules of the value.

The client sends no name of its device. The server knows a paired device from its key, and each client on the Unix socket runs on the host. So the server picks the settings of the device, and `mu client` cannot get the settings of another device by a wrong name. Only `mu config show`, `mu device get` and `mu surface get` ask for the configuration of another device or of its surface, to show it.

The client also brings the name of its [surface](/decisions/surfaces/#the-identity-of-a-surface), from the flag `--surface` or else `default`. The server finds the surface of that name on the device of the connection, so a name never reaches a surface of another device. The call `OpenSurface` gives the id of the surface, and `GetClientConfig` takes that id.

### The layer order

The client configuration merges from these layers, from first to last:

1. The defaults.
2. `clients/global.toml`.
3. `clients/kinds/<kind>.toml`. The only kind is `tui`.
4. `clients/os/<os>.toml`, for `macos` or `linux`.
5. `clients/devices/<id>.toml`, the settings of one device by its [id](/decisions/ids-and-names/#the-id-of-a-device).
6. `clients/surfaces/<device id>/<surface id>.toml`, the settings of one surface by its [id](/decisions/ids-and-names/#the-id-of-a-surface).

A field takes its value from the last layer that sets it. The table `[keys]` merges key by key. The call `GetClientConfig` returns the merged configuration of one kind, one OS, one device and at most one surface of it. The reply also holds the revision, the layer that set each field, and the notices.

### A bad client layer

A bad world or a bad `server.toml` stops the start of the server. A bad client layer does not. The server skips the whole layer, writes one line to stderr, and sends a notice to each client that the layer applies to. The client runs with the good layers.

### A reload

`mu config reload` makes the server read its directory again. The server applies the client layers and the worlds, and each attached client gets the new configuration with no restart. A reload never closes the session of a world. An open session takes each new setting at once, except the address, the TLS and the login, which wait for the next connect. A world with a bad file keeps its last good values. A change to `server.toml` applies only at the restart of the server. The page [Server and clients](/architecture/server-and-clients/) shows the start of a client and a reload.

### A write of a world

`mu world add` and `mu world remove` are the first writes of a world through the API, with the calls `AddWorld` and `RemoveWorld`. The server checks a new world with the same checks as the files before it writes, and a refused call writes nothing. Each call applies only its own world. It never applies another hand edit. A user can still write each file by hand and run `mu config reload`.

`mu world rename` is the third write of a world, with the call `RenameWorld`. It gives one world a new name. The server moves the character file, the scripts of the character, the item of the password that it made, the layout entries and the history. It also writes the new name into the key bindings of the client layers whose entry takes a world. It does the same for each list of worlds of a layout file that holds the old name. So a rename of a world also writes client layers and layout files. A refused call writes nothing. If a step fails, the server undoes each step before it. The guide [World configuration](/guides/configuration/) names the steps and the repair after a crash.

`AddWorld` chooses the host of a game and the environment variable whose value the server sends at login. So `AddWorld`, `RemoveWorld` and `RenameWorld` need the scope `owner`. The server checks the scope of the caller before it runs a call. Today each caller comes through the private Unix socket, which only the owner of the server can reach, and which gives this scope. The decision [API access](/decisions/api-access/) states the scopes.

### A write of a layout

Each layout file has a version, which is a hash of its bytes. The server computes the version from the file and stores nothing. So a change by hand gives a new version too, and the version stays the same across a restart. A built-in layout has no file and no version.

`SaveLayout` names the version that the change started from. The server reads the file directly before the write, and compares the two:

| The save names | The file | Result |
|---|---|---|
| A version | Holds that version | The server writes the file, and the answer holds the new version |
| A version | Holds another version | The server refuses the save, and the error holds the version of the file |
| A version | Does not exist | The server refuses the save |
| No version | Does not exist | The server writes a new file |
| No version | Exists | The server refuses the save, and the error holds the version of the file |

A refused save writes nothing, also not the settings of the device or of the surface. A client replaces an existing layout only when it names the version of that layout, so it first learns that the layout exists.

`EditLayout` names no version, because the server itself reads the file, applies one change and writes the result. It replaces another layout only if the call asks for it.

The server compares and writes under one lock, so two saves through the API never take away each other's change. An editor does not take that lock. A change by hand in the short time between the read and the write is lost.

A later write of another configuration file can use the same rule.

### Who gets the choice of a layout

A command in the client that chooses a layout writes the choice into the settings of its surface. So the choice never changes the screen of another client. But a layout file can serve more than one surface. If a command such as `/layout-save` changes the file, the change shows on each surface that uses it. `mu layout` in a shell writes the choice into the settings of the device, and `--surface` names a surface of that device. A choice is the field `layout`, or the entry of one world or one game in `[world-layouts]`. A surface that holds the same choice keeps its own, because its settings come later in the order, and the verb names each such surface. But the entry of a world or a game comes before the field `layout` of every layer. So an entry in the settings of the device also applies on a surface that sets only `layout`, and the verb does not name that surface.

### A write of the settings of a device or a surface

`mu device edit` gets the settings of a device with the call `GetDeviceSettings` and writes them with `SaveDeviceSettings`. The save follows the rule of a layout: it names the version that it started from, and the server refuses it if the file holds another version. The server also refuses a text that is a bad client layer. `mu surface edit` does the same with `GetSurfaceSettings` and `SaveSurfaceSettings`.

`mu device set` and `mu device unset` change one field with the call `SetDeviceField`, and `mu surface set` and `mu surface unset` use `SetSurfaceField`. These calls name no version. The server reads the settings, changes the one field and writes them under one lock, so two changes at the same time both stay. It keeps each other field and each comment outside the value, and a comment on a line that it removes goes with the line. It refuses a change of settings that are a bad client layer before or after the change.

A revoke of a device deletes its settings and the settings of its surfaces, and `mu surface remove` deletes the settings of one surface.

### A migration

A new build can read a configuration file in a new form. The server never moves a file to the new form by itself. A file in an old form that no longer loads gets a notice that names the step and `mu migrate --apply`, and the player runs that verb.

`mu migrate --apply` writes through the server that runs, with the call `MigrateConfig`. So the server writes its own directory under the same lock as each other write, and then reloads. If no server runs, the verb writes the files in its own process. In both cases each write passes the same functions, so a link stays a link and a file keeps its mode. `MigrateConfig` writes configuration files, so it stays behind a transport that only the owner of the server can reach, as `AddWorld` does.

Before a step changes a file, the run keeps the text before the step as `<file>.before-<step>`, with the mode of the file. A copy of a run that succeeds stays, and mu never deletes it. The run checks each new text with the check of a load before it writes. If a step gives a file that does not load, or a file changed by hand during the run, the run fails. It then writes back each file that it changed and removes each copy that it made, so the directory is as before the run. If that undo itself fails at a file, the error names the file and its copy, and the player can put it back by hand.

`mu migrate --restore --apply` puts the files back. For each file with copies, it takes the copies from the last step to the first. It puts a copy back only if the step, run on the copy, gives the present text of the file. A file that a player edited after the migration fails that compare, so the restore names it and leaves it as it is. A restore with a server runs through `MigrateConfig` too.

## Reason

A lease is a lock that one client holds while it edits. The server does not use one for a layout. An editor or a sync tool does not know the lease, so it changes the file anyway. The server also has to end the lease of a client that went away. A version needs no state in the server, and it finds each change, whoever made it.

Before this decision, each `mu client` read its own configuration file. So two clients of one server with two different files showed different keys and a different echo line. A remote client has no file to read. One owner of the configuration gives each client of one server the same configuration. It also gives one place for a later write through the API.

The server skips a bad client layer and does not stop. A bad world can connect to the wrong host, so it stops the start. A bad client layer only loses some key bindings. If the server stopped for it, every client of that server stops.

The client needs the server URL and the wait before a server answers. So these values cannot come from the server.

## Later work

- Writes of the other client settings through the API, with a compare of the version before each write. The server checks each write with the same checks as a layer file. Remote clients and an MCP server use these writes.
- A prominent notice for a bad layer.
- A reload of `server.toml`.

## Source

The OpenSpec change `config-store` recorded it. The OpenSpec change `layout-versions` recorded the version of a layout. The OpenSpec change `surfaces` recorded the settings of a surface.
