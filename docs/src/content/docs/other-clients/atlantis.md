---
title: Coming from Atlantis
description: "A move from Atlantis to mu: what you keep, what you gain and what you lose today."
sidebar:
  label: Atlantis
  order: 3
---

Atlantis is a Mac app. `mu` runs in a terminal today, so the move changes how your evening looks. This page tells what stays, what is new and what `mu` does not do yet.

Each statement about Atlantis links to its source: [the site of Atlantis](https://www.riverdark.net/atlantis/), [its version history](https://www.riverdark.net/atlantis/history.php) or [its user manual](https://www.riverdark.net/atlantis/downloads/userguide.pdf). The sources were read in December 2026.

## What you keep

| You have | In Atlantis | In `mu` |
|---|---|---|
| A view of its own for pages or for a channel | [Spawns](https://www.riverdark.net/atlantis/history.php) | Streams and outputs. A line rule puts a line into a stream, and an output shows one or more streams. Read [An output for each channel](/guides/layouts/#an-output-for-each-channel) |
| One entry for each character on each game | [A name such as `Jeanne@Firan`](https://www.riverdark.net/atlantis/downloads/userguide.pdf) | An id such as `alpha/aria`: the game, a `/` and the character |
| Tabs | [A tabbed display](https://www.riverdark.net/atlantis/history.php) | The top row lists your worlds. A layout can also show [tabs of a group](/guides/layouts/#tabs-of-a-group) |
| An encrypted connection, also to a game with a certificate that signs itself | [SSL, with support for self-signed certificates](https://www.riverdark.net/atlantis/history.php) | TLS, and a pin for one certificate. Read [TLS and the pin](/guides/configuration/#tls-and-the-pin) |

`mu` knows the page and channel lines of TinyMUX, AresMUSH and Evennia. So on such a game, you write no rule for the pages and the channels.

## What you gain

- `mu server` holds the connections. If you quit the client or close the terminal, your characters stay logged in. The page [Stay connected](/tour/#stay-connected) shows it.
- The journal keeps each line of each world, and you open no log first. Atlantis writes [logs](https://www.riverdark.net/atlantis/history.php) that you open.
- `mu` also runs on Linux. So the server can run on a machine that stays on, and a laptop joins it with a link and six digits. The guide [Devices on other machines](/guides/devices/) tells how.
- A [Lua script](/guides/configuration/#lua-scripts) can change, drop or refuse a line that you send. [The site of Atlantis](https://www.riverdark.net/atlantis/) says that its own scripts no longer work.

## What you lose today

| You have in Atlantis | In `mu` today |
|---|---|
| [A Mac app](https://www.riverdark.net/atlantis/), with [a toolbar](https://www.riverdark.net/atlantis/history.php) | A terminal client. A Mac app is planned, and it has no date |
| [Highlights and events](https://www.riverdark.net/atlantis/downloads/userguide.pdf) | Not yet. When a line arrives, no rule and no script colors it or sends a command |
| [The Address Book](https://www.riverdark.net/atlantis/history.php) | No form adds a world. You add a world with `mu world add` in the shell |
| [The MUSH Text Editor](https://www.riverdark.net/atlantis/history.php) | No such editor. The editor of the client holds the text that you type |
| [Logs as HTML](https://www.riverdark.net/atlantis/history.php) | The journal is a file of the server, and `mu` writes no HTML. Ctrl+F opens [the search view](/guides/client/#the-search-view) on the journal |

## Move your worlds

`mu` does not read the files of Atlantis. For each character of your Address Book, run `mu world add` one time, with the host, the port and the type of the game:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria
```

The page [Your first world](/start/first-world/) goes on from there, with the password and the first connect.
