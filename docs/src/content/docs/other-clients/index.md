---
title: mu and other clients
description: What mu, TinyFugue, Atlantis and Potato do, with a source for each statement about another client.
sidebar:
  label: Comparison
  order: 1
---

This page puts `mu` next to three clients that many players use: TinyFugue, Atlantis and Potato. Each statement about another client links to the page that says so. The sources were read in December 2026. A client can change after that. If a source and this page disagree, the source is right.

Each row needs a source for each of the three clients. A subject with no such source has no row.

| | `mu` | TinyFugue | Atlantis | Potato |
|---|---|---|---|---|
| Where it runs | macOS on Apple silicon, and Linux | [UNIX-like systems, macOS among them, and Windows](https://tinyfugue.sourceforge.net/) | [macOS](https://www.riverdark.net/atlantis/) | [Windows, Linux and macOS](https://www.potatomushclient.com/) |
| What you see | A terminal client. A server holds the connections | [A terminal client](https://tinyfugue.sourceforge.net/) | [A Mac app](https://www.riverdark.net/atlantis/) | [A graphical program](https://www.potatomushclient.com/) |
| Views for what you read | Panes that you arrange. A pane shows one or more streams, such as your pages or one channel | [One part for input and one for output, and a virtual window for each game](https://tinyfugue.sourceforge.net/) | [Spawns](https://www.riverdark.net/atlantis/history.php) | [Spawn windows](https://github.com/talvo/potato/wiki/Spawns) |
| A record of the game | The journal keeps each line of each world, and you switch on nothing | [A log of a session in a file](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | [Logs, also as HTML](https://www.riverdark.net/atlantis/history.php) | [A log in a file, also as HTML](https://github.com/talvo/potato/wiki/Logging) |
| Highlights and triggers | Not yet. A line rule puts a line into a stream, and a Lua script changes a line that you send | [Triggers, hooks, highlights and gags, with a script language](https://tinyfugue.sourceforge.net/) | [Highlights and events](https://www.riverdark.net/atlantis/downloads/userguide.pdf). [Its site](https://www.riverdark.net/atlantis/) says that the scripts no longer work | [Events](https://github.com/talvo/potato/wiki/Events) that color a line, hide it, show it in a spawn window or send an answer |
| Encryption | TLS, and a pin for one certificate | [SSL](https://tinyfugue.sourceforge.net/) | [SSL](https://www.riverdark.net/atlantis/history.php) | [SSL](https://github.com/talvo/potato/wiki/ConfigureWorldsBasics) |
| Text in other alphabets | UTF-8 | [Locale support](https://tinyfugue.sourceforge.net/) | [UTF-8](https://www.riverdark.net/atlantis/history.php) | [Unicode](https://www.potatomushclient.com/) |

## What the table does not show

The next points are about `mu` alone. They have no row, because a row needs a source for each other client.

- `mu server` holds the connections. If you quit the client or close the terminal, your characters stay logged in. The page [Stay connected](/tour/#stay-connected) shows it.
- The journal also keeps what you typed. So the [history search](/guides/client/#the-history-search) and the [search view](/guides/client/#the-search-view) show the same lines in each client, also after a restart.
- A second machine joins the same server with a link and six digits. The guide [Devices on other machines](/guides/devices/) tells how.

## What mu does not do yet

`mu` is young. The landing page lists [what mu does not do yet](/#what-mu-does-not-do-yet). Read that list before you move your evening.

## If you come from one of them

- [Coming from TinyFugue](/other-clients/tinyfugue/)
- [Coming from Atlantis](/other-clients/atlantis/)
- [Coming from Potato](/other-clients/potato/)
