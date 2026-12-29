---
title: Coming from Atlantis
description: "A move from Atlantis to mu: what you keep, what you gain and what you lose today."
sidebar:
  label: Atlantis
  order: 3
---

Atlantis is [a Mac app](https://www.riverdark.net/atlantis/). `mu` runs in a terminal today, on macOS on Apple silicon and on Linux. So the move changes how your evening looks. This page tells what stays, what is new and what `mu` does not do yet.

Each statement about Atlantis links to its source: [the site of Atlantis](https://www.riverdark.net/atlantis/), [its version history](https://www.riverdark.net/atlantis/history.php) or [its user manual](https://www.riverdark.net/atlantis/downloads/userguide.pdf). The sources were read in December 2026. The site says that a rewrite of Atlantis is in progress, so compare this page with the site.

## What you keep

| You have | In Atlantis | In `mu` |
|---|---|---|
| A view of its own for pages or for a channel | [Spawns](https://www.riverdark.net/atlantis/history.php) | Streams and outputs. A line rule puts a line into a stream, and an output shows one or more streams. Read [An output for each channel](/guides/layouts/#an-output-for-each-channel) |
| One entry for each character on each game | [A name such as `Jeanne@Firan`](https://www.riverdark.net/atlantis/downloads/userguide.pdf) | A name such as `alpha/aria`: the game, a `/` and the character |
| Tabs | [A tabbed display](https://www.riverdark.net/atlantis/history.php) | The world tab row lists your worlds. A layout can also show [tabs of a group](/guides/layouts/#tabs-of-a-group) |
| An encrypted connection, also to a game with a certificate that signs itself | [SSL, with support for self-signed certificates](https://www.riverdark.net/atlantis/history.php) | TLS. For a certificate that signs itself, the first connect fails and shows a fingerprint. You compare it and write it as a pin, and again after each renewal. Read [TLS and the pin](/guides/configuration/#tls-and-the-pin) |

`mu` knows the page and channel lines of TinyMUX, AresMUSH and Evennia. So on such a game, you write no rule for the pages and the channels.

## What you gain

- `mu server` holds the connections. If you quit the client or close the terminal, your characters stay logged in. The page [Stay connected](/tour/#stay-connected) shows it. If the machine of the server sleeps, the games drop. A server on another machine keeps them.
- The journal keeps each line of each world from the first connect, and you open no log first. Ctrl+F searches it.
- `mu` also runs on Linux. So the server can run on a machine that stays on, and a laptop joins it with a link and six digits. The guide [Devices on other machines](/guides/devices/) tells how.
- A [Lua script](/guides/configuration/#lua-scripts) can change, drop or refuse a line that you send.

## What you lose today

| You have in Atlantis | In `mu` today |
|---|---|
| [A Mac app](https://www.riverdark.net/atlantis/), with [a toolbar](https://www.riverdark.net/atlantis/history.php) | A terminal client. A Mac app is planned, and it has no date |
| [Highlights and events](https://www.riverdark.net/atlantis/downloads/userguide.pdf) | In part. A [line rule](/guides/configuration/#line-rules) colors a line or [the text that it matches](/guides/configuration/#colors-for-a-name-or-a-line). It also puts a line into a stream, also into [a stream that no pane shows](/guides/layouts/#quiet-streams). No rule and no script sends a command for a line of the game |
| [Aliases and hotkeys](https://www.riverdark.net/atlantis/history.php) | No alias. A key runs an action of the client. With `pane-tab-send` and a text, a key pages the persons of [the tab in front](/guides/layouts/#tabs-of-a-group), such as `"f6" = "pane-tab-send see you"`. No key sends another text of your choice to the game |
| [The Address Book](https://www.riverdark.net/atlantis/history.php) | No form adds a world. You add a world with `mu world add` in the shell |
| [The MUSH Text Editor](https://www.riverdark.net/atlantis/history.php) | No such editor. The editor of the client holds the text that you type |
| [Logs in a file, also as HTML](https://www.riverdark.net/atlantis/history.php) | `mu` writes no log file. You read the journal in the client, and Ctrl+F opens [the search view](/guides/client/#the-search-view) on it |
| [An upload of a file](https://www.riverdark.net/atlantis/history.php) | No command sends a file |
| [A client for MUDs, MUSHes, MUXes, MOOs and MUCKs](https://www.riverdark.net/atlantis/) | Built-in types for TinyMUX, AresMUSH and Evennia. A game of another kind needs a type that you write, as [Types and extends](/guides/configuration/#types-and-extends) says |

The landing page lists more of [what mu does not do yet](/#what-mu-does-not-do-yet).

## Move your worlds

`mu` does not read the files of Atlantis. For each character of your Address Book, run `mu world add` one time, with the host, the port and the type of the game:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria
```

If the world used SSL, give the port for TLS and add `--tls`. Without it, the login line goes to the game with no encryption.

The page [Your first world](/start/first-world/) goes on from there, with the password and the first connect.
