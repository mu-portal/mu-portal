---
title: Devices on other machines
description: Pair a device with the server, list, revoke and forget devices, leave a server, and choose the relays.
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
| `owner` | Also change the worlds, the secrets and the server, and back up the journal |

A device cannot add a world with a [secret reference](/guides/secrets/), whatever its scope is, because the reference could send another secret of the server to a host of its choice. `mu world add` on a device asks for the password instead. A device also cannot add a new game that gets a login from its type or from `global.toml`, or a new game that has an old character file. Add these worlds on the machine of the server.

No scope lets a device pair or revoke another device. To change the scope, pair the device again with another `--scope`. The server then replaces the old entry, and a client that runs on the device connects again with the new scope.

## The names

Each side has a name, by the rules of a [device name](/guides/client/#the-device-name).

| Name | Where it comes from |
|---|---|
| The device, on the server | `mu join --device`, then `MU_DEVICE`, then the host name of the device |
| The server, on the device | `mu join --name`, then the name in the link |
| The server, in the link | `mu pair --device`, then `MU_DEVICE`, then the name that the server kept, then the host name of the host |

If a host name does not fit the rules, or if the name is in use, the verb offers a random name of two words, such as `blue-fox`. Press Enter to take it, or type another name.

The name of the device on the server is only for the list of the devices. A client still picks its client layer by its own [device name](/guides/client/#the-device-name), as on the machine of the server.

## List and revoke the devices

On the host, `mu device list` shows each paired device, and each device name of a client on the host itself:

```text
desk    host  -           attached                    alpha/aria  -
laptop  play  2026-12-20  last used 2026-12-22 21:40  beta/bryn   3f9a1c0b7d2e4856
```

The columns are:

1. The device name.
2. The [scope](#choose-what-a-device-can-do), or `host` for a client on the host.
3. The day of the pairing.
4. `attached` while `mu client` runs on the device, or else the time of the last use. A device that never ran it shows `not attached`. A device with the scope `read` reports nothing, so it shows `not attached`, or its last use from before you paired it again with `read`.
5. The current world. After you restore a backup of the journal, a device can show no current world here. The next report of the device gives it again, at the latest when `mu client` starts there again.
6. The start of the hash of the key.

A `-` shows that the device has no such value. A machine can have two lines, one as a paired device and one as a client on the host. If the network of a device fails, the device shows `attached` for about 15 seconds more. If there is nothing to list, the verb prints `no devices`.

If you lose a device, run `mu device revoke <name>` on the host. The server closes the open connections of the device before the verb ends, and the device cannot connect again. A client that runs on the device shows this warning:

```text
the server desk does not accept this device: run mu pair on its host, and then mu join here
```

The revoke also removes what the server keeps about the last use of the device. Your read positions stay, so no world gets its `*` back.

## Forget old clients on the host

The server keeps a line for each device name that a client on the host used, until you remove it. `mu device forget` removes lines that you do not need:

```sh
mu device forget old-desk
mu device forget 'test-*'
mu device forget --all
```

In a pattern, `*` stands for any text and `?` for one character. Put quotes around such a pattern, because your shell reads these characters first. `--all` takes each client on the host that is not attached.

The verb shows what it found and asks before it removes anything. `--yes` skips the question. It never removes an attached client or a paired device. If a pattern names one of them, or names nothing, the verb says so, removes the other matches, and exits with status 1.

A forgotten client can come back. It gets a new line the next time that it runs.

## Leave a server

On the device, `mu leave <name>` removes the server from the device. It needs no connection. The server still knows the device after that, so also run `mu device revoke` on its host.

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
| Host | The path of the journal with `.devices` after it, such as `mu/journal.db.devices` | The keys of the server and the paired devices |
| Host | The path of the journal with `.presence` after it, such as `mu/journal.db.presence` | The last use, the current world and the read positions of each device |
| Device | `mu/pairing.db` under `XDG_DATA_HOME`, or under `.local/share` in your home directory | The key of the device and the servers that it joined |

Only you can read these files. The files `.devices` and `pairing.db` hold a private key, so do not send them to anybody. A person with a copy of `pairing.db` can use the server as your device until you revoke it.

- If the file of the host is lost, the server gets a new key at the next pairing. Then each device must pair again.
- If the file of the device is lost, the device gets a new key at the next `mu join`. Revoke the old entry on the host, and pair again.
- If you move the journal to another machine, first stop the server with `mu server stop`. Then move the files `.devices` and `.presence` with the journal. The devices then find the server again, and your read positions stay.
- Do not run two servers with a copy of the same data directory. They have the same key, so a device can reach either one. `mu` does not support this.

If the server cannot read the file `.devices`, it leaves the file as it is and takes no new connection of a device. The error of `mu pair` and of `mu device list` names the file. After you repair the file, the server uses it again with no restart.

If the server cannot read the file `.presence`, it writes one warning to its log and leaves the file as it is. It then keeps the presence only until it stops.

A new version of `mu` can change the form of the files `.presence` and `.devices`. The server then first keeps a copy of the old file beside it, such as `mu/journal.db.presence.format-1`. If a file with that name exists, the copy gets a number at the end, such as `mu/journal.db.presence.format-1.2`. You can remove a copy when the new version works for you.

The server deletes these copies when you remove a device, because a copy can still hold that device. `mu device revoke` deletes the copies of both files, and `mu device forget` deletes the copies of `.presence`. If the server cannot delete a copy of `.devices`, `mu device revoke` says that the device is revoked and names the copy. Delete that file yourself. If the server cannot delete a copy of `.presence`, it names the copy in a warning in its log, and it tries again later.

If the server cannot use the file `.presence` at its start, it leaves that file and its copies as they are. It also leaves them when you remove a device, because one of the copies can be the only good file. A warning in the log then names the file. When you do not need these files any more, stop the server and delete them yourself.

A server with `--journal-kind memory` keeps nothing, so it cannot pair a device.

## If a device does not connect

1. On the host, run `mu server status`. The line `iroh:` tells the state, as the guide [The server process](/guides/server/#status) shows.
2. If the server does not run, start it. A device cannot start a server on another machine.
3. If the device shows that the server does not accept it, pair it again.
4. If the device shows that the server cannot read its devices, read the log of the server. It names the file and the reason.
5. If `mu join` gets no answer, run `mu pair` again. The link can be too old or used.

The network of the device must allow UDP or a connection with HTTPS to the relays. A network that blocks both has no way through.
