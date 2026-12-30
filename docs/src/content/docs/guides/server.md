---
title: The server process
description: Start, stop, restart and check mu server, and tell which build runs.
sidebar:
  order: 7
---

This guide shows how to start, stop and restart `mu server`, and how to see which build runs.

`mu server` with no verb serves in the foreground, until SIGINT or SIGTERM stops it.

## The verbs

| Verb | What it does |
|---|---|
| `mu server start` | Starts a server in the background and waits until it answers |
| `mu server stop` | Stops the running server and waits until it released its socket |
| `mu server restart` | Checks the command of the server, then runs it again |
| `mu server status` | Shows whether a server runs, and what it is |

Each verb takes the server URL from `--server`, then `MU_SERVER`, then the default socket. The verbs act only on a server of this machine. If the URL names a [joined server](/guides/devices/), a verb changes nothing and exits with status 1. `MU_SOCKET` and `--socket` name the socket of a server in the foreground, and the verbs do not read them. A server flag before a verb, such as `mu server --socket s.sock stop`, is a usage error.

Each step of a verb waits at most the `connect_wait` time of the URL. The default is 5 seconds.

## Start

`start` takes `--config` and gives it to the new server. The new server writes its output to `server.log` next to the socket. If the new server does not answer, `start` names that file.

If a server already runs, `start` says so and exits with status 0. It does not apply a `--config` flag to that server, and the message says so.

## The journal

The server records each event in its journal. By default, the journal is the file `mu/journal.db` under `XDG_DATA_HOME`. If `XDG_DATA_HOME` is unset, empty or relative, the file is `.local/share/mu/journal.db` under `HOME`. The server creates the file and its directory.

| Flag | Variable | What it does |
|---|---|---|
| `--journal-kind <db\|memory>` | `MU_JOURNAL_KIND` | Chooses the kind of journal. `db`, the default, is a SQLite file. `memory` keeps the journal in memory, with no file, and a restart loses it |
| `--journal-file <path>` | `MU_JOURNAL_FILE` | Keeps the journal of the kind `db` in another file |

A flag wins over its variable. A journal file with the kind `memory` is a usage error with status 2, also when the file comes from `MU_JOURNAL_FILE`.

The file keeps every event across a restart, with no limit. There is one exception: the first start of a new version of mu can [remove prompts with no visible text](/guides/journal-backup/#after-an-upgrade-of-mu) from an older file. Each journal has a journal id. A client that reads the same journal after a restart keeps its events and reads on from the next number.

The file has the mode 0600, and a new directory has the mode 0700. Only one server can use a file at a time.

The journal masks the configured login password of each world. It keeps each other line as you typed it, because any line can hold a secret and no rule can find each one.

The server does not start, and exits with status 1, in these cases. The error names the file or the directory.

- Another server uses the file.
- The path of the file is a symbolic link, a directory or another thing that is not a plain file.
- The file is not a journal of mu, or has another format.
- A file of SQLite lies next to the journal: a `-journal` file, or a `-wal` file next to a journal with no data. The error names that file.
- An event of the file does not match its hash. The error names the first bad event, as `event <n>`.
- The directory of the file cannot be made, or it gives access to the group or to others, or another user owns it.
- A directory above the file belongs to another user than root, or the group or others can write it with no sticky bit.

The server does not change a file that it refuses, or its `-wal` file. If you do not need the old events, move the file away and start the server again. The [journal storage decision](/decisions/journal-storage/) describes the file and its hash chain. The [backup guide](/guides/journal-backup/) tells how to keep a copy of the events, and how to restore it.

## The pictures

If you turn the pictures of the games on, the server keeps each picture that it gets, so that it asks the host only one time. The guide [Configuration](/guides/configuration/#pictures) tells how to turn them on.

The pictures are in the file `mu/images.db` under `XDG_CACHE_HOME`. If `XDG_CACHE_HOME` is unset, empty or relative, the file is `.cache/mu/images.db` under `HOME`. The server makes the file with the first picture, so there is no file if the pictures are off. Only you can read it, because it has the mode 0600. The journal kind `memory` does not change this.

The file holds at most 512 MiB of pictures and 10000 URLs. When it is full, the server drops what nobody looked at for the longest time. The server never shows a picture 30 days or more after it got it. It then asks the host again. It deletes such an old picture from the file when it next opens the file or adds a picture.

You can delete the file. Stop the server first, and delete `images.db` with the files `images.db-wal` and `images.db-shm`, if they are there. The server makes a new file and asks the hosts again for the pictures that you look at.

If the file is damaged, or a newer `mu` made it, the server logs one warning and starts a new file. If the server cannot write the file, it logs one warning and keeps the pictures in memory until it stops. At most 32 MiB of pictures are in memory.

## Secrets

The table `[secrets]` of `server.toml` sets where the server stores the password of a world. `mu secret` keeps the secrets of the server itself, such as the token of 1Password. The guide [Secrets and passwords](/guides/secrets/) tells both.

## Devices on other machines

A device on another machine reaches the server over iroh, a library that connects two machines through home routers. The server uses iroh only while a device is paired or a pairing is open. The table `[iroh]` of `server.toml` turns it off or names other relays:

| Field | Default | What it does |
|---|---|---|
| `enabled` | `true` | With `false`, no device can connect or pair |
| `relays` | The public relays of n0 | The `https://` URLs of the relays that help both sides to find each other. An empty list uses no relay |

A relay that is no `https://` URL stops the start of the server, and the error names the field. The guide [Devices on other machines](/guides/devices/) shows how to pair a device, and where the server keeps its keys.

## The watcher of the scripts

The server applies a saved Lua script with no reload. The section [A saved script](/guides/configuration/#a-saved-script) of the configuration guide tells what a pass does.

| Flag | Variable | What it does |
|---|---|---|
| `--script-watch <on\|off>` | `MU_SCRIPT_WATCH` | Turns the watcher of `scripts/` on or off. `on` is the default. With `off`, only `mu config reload` applies a changed script |

A flag wins over its variable. Another value is a usage error with status 2.

## Stop and restart live worlds

A live world is in any state but disconnected: connected, connecting or waiting to reconnect. If a world is live, `stop` and `restart` change nothing, name each live world and exit with status 1.

To end the sessions of those worlds, add `--force`.

`stop` with no server exits with status 0. `restart` with no server exits with status 1 and starts nothing.

## What a restart does

1. The server runs its own command in a check mode. The check reads the configuration, the directories of the journal file and the first bytes of the file. It opens no socket, no world and no journal, because the running server holds the lock of the file.
2. If the check fails, or takes 4 seconds, the server keeps running. `restart` prints the reason. The check also fails if the configuration directory is gone.
3. The server stops its worlds.
4. The server runs its command again, in the same process.

A restart keeps the process id, the flags, the environment, the working directory and the log. It runs the same command name, so an upgrade at that path or link takes effect.

An update with Homebrew is such an upgrade, because the link stays the same. An update with mise is not: each version has its own path, and a restart runs the old path again. So run `stop` before that update and `start` after it, as [Install](/start/install/#mise) tells.

After a restart, each world that was live connects again. A world that was disconnected stays disconnected, even with `autoconnect`. If the server was about to connect a world, for example directly after a start, the world connects after the restart. A new world follows its `autoconnect`.

So a restart does not apply a changed `autoconnect` to a world that the server already has. For that change, run `stop` and then `start`.

To apply a change of a world with no restart, run `mu config reload`, as [Configuration](/guides/configuration/) tells.

A restart loses these things:

- the sessions with the games, which start again with a new login
- the lines that the server recorded, only with `--journal-kind memory`
- the game text in the panes of each attached client
- the lines that wait in a client to be sent, which go back to the editor

A restart keeps the old environment. If you changed a variable, such as a password that a world reads with `env:`, run `stop` and then `start`.

If SIGINT or SIGTERM arrives during a restart, the server stops and does not run again.

## Status

```text
running (process 4121) on /run/user/1000/mu/server.sock
version: <version> (<commit> <date>)
this mu: <version> (<commit> <date>)
build:   same
config:  /home/you/.config/mu
journal: /home/you/.local/share/mu/journal.db
worlds:  2 connected of 5
iroh:    on, 1 paired device, 0 connected
```

The line `journal` shows the absolute path of the journal file, or `memory`.

The line `iroh` shows the way for devices on other machines:

| Value | Meaning |
|---|---|
| `off` | `server.toml` turns iroh off, or the journal is in memory |
| `idle` | No device is paired, and no pairing is open. The server contacts no relay |
| `on` | iroh runs. The line counts the paired devices and the connected ones |
| `failed` | iroh did not start, or the server cannot use the file of its devices. A warning on stderr gives the reason |

If the binary of the server and your binary differ in size or modification time, the line `build` says `different`. If one of the files cannot be read, it says `unknown`. If the command name of the server leads to your `mu`, restart the server to run it. A copy of the same binary with another time also counts as different.

| Exit status | Meaning |
|---|---|
| 0 | A server runs |
| 3 | No server runs |
| 1 | Something else is wrong, such as a server that does not answer |

## The build of mu

`mu version` prints the name, the version, the short commit id and the commit date. `-dirty` follows the id of a build with uncommitted changes to tracked files. A build without git shows `unknown`.

`mu version --verbose` adds one line for each of these:

- the commit and the commit date
- the build time
- `ci` or `local`, which says whether `CI` was set at the build
- the profile, the target and the compiler

Cargo does not record these facts again at each build. So the commit id, the build time and the `-dirty` mark can be old. The line `build` of `status` does not have this limit.
