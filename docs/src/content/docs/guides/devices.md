---
title: Devices on other machines
description: Pair a device with the server, list, rename, edit and revoke devices, leave a server, and choose the relays.
sidebar:
  order: 8
---

This guide shows how to use `mu` on one machine with a server on another one. The machine of the server is the host, and the other machine is the device. The two machines find each other through home routers, so you open no port and need no VPN.

A device must pair with the server one time. After that, it proves its own key on each connection. The decision [Device pairing](/decisions/pairing/) gives the reason.

## Pair a device

You need a shell on the host for this, because only the host can add a device.

1. On the host, run `mu pair`. If no server runs, it starts one. Then it shows a QR code and a link that starts with `mu://pair/`. If the terminal is too small for the code, it shows the link alone.
2. On the device, run `mu join`, paste the link and press Enter.
3. Compare the six digits on the device with the six digits on the host.
4. If they are the same, type `y` on the host.

The host shows this:

```text
mu pair: run mu join on the device, and give it the link. The link works for five minutes
mu pair: laptop asks to pair with the scope play, and its code must be 402917. Does it show this code? Type y or yes
mu pair: laptop is paired
```

The device shows this:

```text
mu join: the code is 402917. Compare it with the code on the host, and answer there
desk: joined
```

If the two codes differ, answer `n`. Another person can then be between the two machines. Run `mu pair` again for a new link.

Treat the link as a secret until the pairing ends. It works for one device and for five minutes. `mu join` takes the link only from its standard input, so the link does not go into the history of your shell. If you stop `mu pair`, the link stops too.

Now run `mu` on the device. It opens the client on the server that you joined. The guide [The client configuration](/guides/client/#the-server-url) tells which server a verb uses if you joined more than one.

## Choose what a device can do

A device has a scope, which is the set of the calls that the server allows it. Give it with `mu pair --scope <scope>`:

| Scope | What the device can do |
|---|---|
| `read` | See the worlds, their lines, and the names and the patterns of the line rules that give a style |
| `play` | Also send lines, connect worlds, reload the configuration and change the layouts. This is the default |
| `owner` | Also change the worlds, the secrets and the server, back up the journal, and list, rename, edit and revoke the devices and their surfaces |

A client on a device with the scope `read` runs no [surface](/guides/client/#the-surfaces-of-a-device). So `mu client` starts there with the first world and the layout of the device each time, and you can start it in any number of terminals. If you pair a device again with the scope `read`, the server keeps the surfaces that the device had.

A device cannot add a world with a [secret reference](/guides/secrets/), whatever its scope is, because the reference could send another secret of the server to a host of its choice. `mu world add` on a device asks for the password instead. A device also cannot add a new game that gets a login from its type or from `global.toml`, or a new game that has an old character file. Add these worlds on the machine of the server.

No scope lets a device pair another device, so only the host can add one. To change the scope, pair the device again with another `--scope`. The server then replaces the old entry, and a client that runs on the device connects again with the new scope.

## The host is a device too

The host becomes a device when `mu client` first runs on it, or when a verb such as `mu layout use` first writes its settings. Each client that uses the socket of the server is a client of the host. So two terminals on the host have the same device name and the same settings of the device. Each terminal runs a [surface](/guides/client/#the-surfaces-of-a-device) of its own, which has its own layout and its own current world. The first `mu client` runs the surface `default`, so start the second one with a name: `mu client --surface <name>`. This also holds for a client on another machine that reaches the socket through a forward, such as `ssh -L`. The server cannot tell it from a client on the host. To use another machine as a device of its own, pair it.

The host needs no pairing, and it always has the scope `owner`. You cannot revoke it.

## The names

Each device has a name, by the rules of a [device name](/guides/client/#the-device-name). No two devices of one server have the same name. The server also gives each device an id that never changes, so a new name takes nothing away from the device.

| Name | Where it comes from |
|---|---|
| A paired device | `mu join --device`, then the host name of the device |
| The host | The name that an earlier `mu pair` kept, then the host name of the host, when the host becomes a device |
| The server, on the device | `mu join --name`, then the name in the link, which is the name of the host |

If a host name does not fit the rules, or if the name is in use, `mu join` offers a random name of two words, such as `blue-fox`. Press Enter to take it, or type another name. The host becomes a device with no question. If `mu pair` kept no name and the host name does not fit, it gets the name `host`. If another device has the name, a number follows, such as `desk-2`. Only `mu pair` asks for a name of the host, because the link holds it. It asks when the host is no device yet and its host name does not fit.

`mu pair --device <name>` gives the host a new name, and the link then holds that name.

## Rename a device

`mu device rename <old> <new>` gives a device another name:

```sh
mu device rename laptop travel
```

You can do this while a client of the device runs. The client stays connected, and the device keeps its settings, its scope and its read positions. If another device has the new name, the verb changes nothing and exits with status 1.

Two things keep the old name. A layout that has the name of the device keeps its own name. A device that joined the server keeps the name that it uses for the server, also after a rename of the host.

## List the devices

`mu device list` shows the host and each paired device:

```text
desk    host  -           attached                    alpha/aria  -
laptop  play  2026-12-20  last used 2026-12-22 21:40  beta/bryn   3f9a1c0b7d2e4856
```

The columns are:

1. The device name.
2. The [scope](#choose-what-a-device-can-do), or `host` for the host.
3. The day of the pairing.
4. `attached` while `mu client` runs on the device, or else the time of the last use. A device that never ran it shows `not attached`. A device with the scope `read` reports nothing, so it shows `not attached`, or its last use from before you paired it again with `read`.
5. The current world, which is the one that a client of the device reported last. `mu surface list` shows the current world of each surface. After you restore a backup of the journal, a device can show no current world here. The next report of the device gives it again, at the latest when `mu client` starts there again.
6. The start of the hash of the key.

A `-` shows that the device has no such value. If the network of a device fails, the device shows `attached` for about 15 seconds more. If there is nothing to list, the verb prints `no devices`.

`mu device show <name>` shows one device with its [settings](#change-the-settings-of-a-device). With `--json`, both verbs print the name, the id, the scope, the last use and the current world of each device for a program. The output also says whether the device is the host and whether it is attached. `mu device show --json` adds the settings. The output does not hold the day of the pairing or the hash of the key.

The verbs of `mu device` also work on a paired device with the scope `owner`. So you can manage the devices of a server with no shell on its host. Only `mu pair` needs the host.

## Change the settings of a device

A device can have settings of its own, such as its keys and its layout. They are a [client layer](/guides/client/#the-client-layers) for that one device. `mu device edit` opens them in your editor:

```sh
mu device edit laptop
```

The verb takes the editor from `VISUAL`, then from `EDITOR`, and else it uses `vi`. When you save the text and leave the editor, the server checks it and writes it. The clients of the device then take the new settings with no restart. The settings apply to each [surface](/guides/client/#the-surfaces-of-a-device) of the device. If a surface has a value of its own for the same field, that value wins there.

If the server refuses the text, the settings stay as they were. The error gives the reason and the path of a file with your text, so you lose nothing. This happens for a wrong field or value, and also if the settings changed while your editor was open. If the editor itself fails, the verb sends nothing, and it keeps a changed text in the same way.

The server keeps the settings in the file `clients/devices/<id>.toml` of its configuration directory. The file has the id and not the name of the device, so a rename does not move it. You can also change the file by hand and run `mu config reload`.

### Change one setting

`mu device set` changes one setting with no editor. Give the name of the device, the path of the field and the value:

```text
$ mu device set laptop echo hide
laptop: saved
```

The path is the name of a field as `mu config show` prints it. For a field in a table, write the names of the tables first, with a dot after each one. Write a key with no quotes, also if the file has quotes around it:

| Command | What it sets |
|---|---|
| `mu device set laptop echo hide` | The field `echo` |
| `mu device set laptop statusline.left world,state` | The list `left` of `[statusline]` |
| `mu device set laptop theme.tab.bold true` | The field `bold` of `[theme.tab]` |
| `mu device set laptop world-layouts.alpha/aria default` | The layout of the world `alpha/aria` |
| `mu device set laptop keys.ctrl+t world-next` | The key Ctrl+T in `[keys]` |
| `mu device set laptop keys.modal.ctrl+t none` | The key Ctrl+T in `[keys.modal]` |

A list has a comma between its entries, and `""` is the empty list. If a path or a value has a space, put quotes around the whole argument for your shell, such as `"keys.leader w n"` or `"world-switch 2"`.

`set` keeps each other field of the settings, and each comment outside the value. A comment inside a list goes with the old list. The server makes the same checks as for `mu device edit`. If it refuses the value, the settings stay as they were, and the error gives the reason. If a surface of the device has a value of its own for the field, the verb names that surface:

```text
$ mu device set laptop echo hide
laptop: saved
default keeps its own echo
```

`mu device unset laptop echo` removes the field from the settings of the device. A comment on the same line or inside the value goes with it, and each other comment stays. The value of an earlier layer, or else the default, then applies. If `set` or `unset` has nothing to change, it prints `laptop: not changed`, and the exit status is 0.

`mu device get` prints the value that a client of the device has for one field, from whatever layer it comes. It does not read the settings of a surface. If a surface has its own value for the field, `mu surface get` prints that value. With `--json`, it also names the source: the file of the layer, or `default`.

```text
$ mu device get laptop echo
hide
$ mu device get laptop keys.alt+right
world-next
```

The layers of a kind and of an OS also give values, so `get` takes `--kind` and `--os` as `mu config show` does. Without `--os`, it uses the OS of the machine where you run the verb, not the OS of the device. If the field has no value, such as a key with no binding, `get` prints nothing to stdout and exits with status 1.

`mu surface get`, `mu surface set` and `mu surface unset` do the same for the settings of one [surface](/guides/client/#list-and-change-the-surfaces).

## Move an old settings file

Before devices had an id, the settings of a device were in a file with its name, such as `clients/devices/desk.toml`. The server does not use such a file any more, and it does not move it. A notice names the file at each start of the server and at each reload. `mu doctor` reports it too.

Move the settings of the host in this order:

1. Run `mu client` one time on the host. The host is a device after that.
2. Run `mu config reload`. The notice now also gives the new path:

   ```text
   clients/devices/desk.toml: the name is not the id of a device, so the server does not use the file; the settings of desk are in clients/devices/01JG3ZK0A1B2C3D4E5F6G7H8J9.toml
   ```

3. Run `mu device show desk`. If it shows settings, do not move the file, because the move replaces them. Copy the lines that you want to keep with `mu device edit desk`, delete the old file, and go to step 5.
4. If it prints `no settings`, go to the configuration directory of the server, and move the file to the new path:

   ```sh
   mv -i clients/devices/desk.toml clients/devices/01JG3ZK0A1B2C3D4E5F6G7H8J9.toml
   ```

5. Run `mu config reload` again.

For a paired device, start with step 2, because it already has an id. The notice gives a new path only if the name of the file is the name of a device. If the device has another name now, `mu device list --json` shows its id. If you do not need the file, delete it.

## Revoke a device

If you lose a device, run `mu device revoke <name>`. The verb asks one question, and `--yes` skips it. The question says that the surfaces of the device go too. If the device or one of its surfaces has settings, the question also names them:

```text
Revoke laptop with its surfaces and delete its settings? [y/N]
```

The server closes the open connections of the device before the verb ends, and the device cannot connect again. A client that runs on the device shows this warning:

```text
the server desk does not accept this device: run mu pair on its host, and then mu join here
```

The revoke also deletes each surface of the device with its settings, and what the server keeps about the last use of the device. Your read positions stay, so no world gets its `*` back.

A device cannot revoke itself, and no device can revoke the host. A stolen device with the scope `owner` can revoke your other devices. If that happens, revoke the stolen device on the host, and pair the others again.

If you pair the device again after a revoke, it is a new device with a new id and no settings. If you pair it again with no revoke before, it keeps its id and its settings.

## Leave a server

On the device, `mu leave <name>` removes the server from the device. It needs no connection. The server still knows the device after that, so also run `mu device revoke` on the host.

## The relays

A relay is a server on the internet that both sides connect to. It helps them to find a direct path. If no direct path exists, it carries the encrypted bytes. A relay sees the network addresses of both sides, the times and the amounts of data. It cannot read the content.

By default, `mu` uses the public relays of n0, the company that makes iroh. The server contacts a relay only while a device is paired or a pairing is open. The table `[iroh]` of `server.toml` changes this:

```toml
[iroh]
# A relay of your own. An empty list uses no relay.
relays = ["https://relay.example.org"]
```

| Field | What it does |
|---|---|
| `enabled` | With `false`, the server uses no iroh. Then no device can connect, and `mu pair` stops with an error. The default is `true` |
| `relays` | The `https://` URLs of the relays. With no field, the server uses the public relays of n0. With an empty list, it uses no relay, and a device reaches it only at an address of the host |

The server reads the table at its start, so run `mu server restart` after a change. Each device gets the new relays at its next connection. If a device cannot connect at the old relays or addresses, pair it again.

## The files

| Machine | File | What it holds |
|---|---|---|
| Host | The path of the journal with `.devices` after it, such as `mu/journal.db.devices` | The keys of the server, and the id and the name of each device and of each surface |
| Host | The path of the journal with `.presence` after it, such as `mu/journal.db.presence` | The last use and the current world of each device and of each surface, and the read positions |
| Device | `mu/pairing.db` under `XDG_DATA_HOME`, or under `.local/share` in your home directory | The key of the device and the servers that it joined |

Only you can read these files. The files `.devices` and `pairing.db` hold a private key, so do not send them to anybody. A person with a copy of `pairing.db` can use the server as your device until you revoke it.

- If the file of the host is lost, the server gets a new key at the next pairing. Then each device must pair again, and each device and each surface gets a new id. The settings of the old ids stay in `clients/devices/` and `clients/surfaces/`, so move the files that you want to keep.
- If the file of the device is lost, the device gets a new key at the next `mu join`. Revoke the old entry on the host, and pair again.
- If you move the journal to another machine, first stop the server with `mu server stop`. Then move the files `.devices` and `.presence` with the journal. The devices then find the server again, and your read positions stay.
- Do not run two servers with a copy of the same data directory. They have the same key, so a device can reach either one. `mu` does not support this.

If the server cannot read the file `.devices`, it leaves the file as it is and takes no new connection of a device. The error of `mu pair` and of `mu device list` names the file. A client on the host still works, but it gets no settings of its device and runs [no surface](/guides/client/#a-client-with-no-surface). After you repair the file, the server uses it again with no restart. If a client on the host started before the repair, start it again. Until then, it has no surface and no settings of its device, and the host does not show as attached.

If the server cannot read the file `.presence`, it writes one warning to its log and leaves the file as it is. It then keeps the presence only until it stops.

A new version of `mu` can change the form of the files `.presence` and `.devices`. The server then first keeps a copy of the old file beside it, such as `mu/journal.db.presence.format-1`. If a file with that name exists, the copy gets a number at the end, such as `mu/journal.db.presence.format-1.2`. You can remove a copy when the new version works for you.

The server deletes these copies when you remove a device, because a copy can still hold that device. `mu device revoke` deletes the copies of both files. If the server cannot delete a copy of `.devices`, `mu device revoke` says that the device is revoked and names the copy. Delete that file yourself. If the server cannot delete a copy of `.presence`, it names the copy in a warning in its log, and it tries again later.

If the server cannot use the file `.presence` at its start, it leaves that file and its copies as they are. It also leaves them when you remove a device, because one of the copies can be the only good file. A warning in the log then names the file. When you do not need these files any more, stop the server and delete them yourself.

A server with `--journal-kind memory` keeps nothing, so it cannot pair a device. The host and its surfaces also get new ids at each start of such a server, so the server does not use the settings files of an earlier run. Put settings that must last into `clients/global.toml`.

## If a device does not connect

1. On the host, run `mu server status`. The line `iroh:` tells the state, as the guide [The server process](/guides/server/#status) shows.
2. If the server does not run, start it. A device cannot start a server on another machine.
3. If the device shows that the server does not accept it, pair it again.
4. If the device shows that the server cannot read its devices, read the log of the server. It names the file and the reason.
5. If `mu join` gets no answer, run `mu pair` again. The link can be too old or used.

The network of the device must allow UDP or a connection with HTTPS to the relays. A network that blocks both has no way through.
