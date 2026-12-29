---
title: mu and other clients
description: What mu, TinyFugue, Atlantis and Potato do, with a source for each statement about another client.
sidebar:
  label: Comparison
  order: 1
---

This page puts `mu` next to three other clients: TinyFugue, Atlantis and Potato. Each statement about another client links to the page that says so. The sources were read in December 2026. A client can change after that. If a source and this page disagree, the source is right.

Each row needs a source for each of the three clients. A subject with no such source has no row. For TinyFugue, the sources describe the original program. The page [Coming from TinyFugue](/other-clients/tinyfugue/) names a later version.

| | `mu` | TinyFugue | Atlantis | Potato |
|---|---|---|---|---|
| Where it runs | macOS on Apple silicon, and Linux | [UNIX-like systems, macOS among them, and Windows](https://tinyfugue.sourceforge.net/) | [macOS](https://www.riverdark.net/atlantis/) | [Windows, Linux and macOS](https://www.potatomushclient.com/) |
| What you see | A terminal client. A server holds the connections | [A terminal client](https://tinyfugue.sourceforge.net/) | [A Mac app](https://www.riverdark.net/atlantis/) | [A graphical program](https://www.potatomushclient.com/) |
| Kinds of game | Built-in types for TinyMUX, AresMUSH and Evennia. A game of another kind needs a type that you write | [Any type of text MUD](https://tinyfugue.sourceforge.net/) | [MUDs, MUSHes, MUXes, MOOs and MUCKs](https://www.riverdark.net/atlantis/) | [MUSH, MUD and other MU* games](https://www.potatomushclient.com/) |
| Views for what you read | Panes that you arrange. A pane shows one or more streams, such as your pages or the channels | [One part for input and one for output, and a virtual window for each game](https://tinyfugue.sourceforge.net/) | [Spawns](https://www.riverdark.net/atlantis/history.php) | [Spawn windows](https://github.com/potatomushclient/potato/wiki/Spawns) |
| A record of the game | The journal keeps each line of each world, and you switch on nothing. `mu` writes no log file | [A log of a session in a file](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | [Logs, also as HTML](https://www.riverdark.net/atlantis/history.php) | [A log in a file, also as HTML](https://github.com/potatomushclient/potato/wiki/Logging) |
| Highlights and triggers | Highlights: a line rule colors a line or the text that it matches. It also puts a line into a stream, also into a stream that no pane shows. Triggers: not yet. A Lua script changes a line that you send | [Triggers, hooks, highlights and gags, with a script language](https://tinyfugue.sourceforge.net/) | [Highlights and events](https://www.riverdark.net/atlantis/downloads/userguide.pdf). [Its site](https://www.riverdark.net/atlantis/) says that the scripts no longer work, and that a rewrite is in progress | [Events](https://github.com/potatomushclient/potato/wiki/Events) that color a line, hide it, show it in a spawn window or send an answer |
| Encryption | TLS. For a certificate that signs itself, you write a pin | [SSL](https://tinyfugue.sourceforge.net/) | [SSL](https://www.riverdark.net/atlantis/history.php) | [SSL](https://github.com/potatomushclient/potato/wiki/ConfigureWorldsBasics) |
| Character sets | UTF-8 or ISO-8859-1 | [Locale support](https://tinyfugue.sourceforge.net/) | [UTF-8](https://www.riverdark.net/atlantis/history.php) | [Unicode](https://www.potatomushclient.com/) |

## What the table does not show

The next points are about `mu` alone. They have no row, because a row needs a source for each other client.

- `mu server` holds the connections. If you quit the client or close the terminal, your characters stay logged in. The page [Stay connected](/tour/#stay-connected) shows it. If the machine of the server sleeps, the games drop. A server on another machine keeps them.
- The journal also keeps what you typed. So the [history search](/guides/client/#the-history-search) shows the same texts in each client, also after a restart. The [search view](/guides/client/#the-search-view) reads the journal too, and it shows the lines of the game and the lines that you sent.
- A second machine joins the same server with a link and six digits. The guide [Devices on other machines](/guides/devices/) tells how.

## What mu does not do yet

`mu` is young. The landing page lists [what mu does not do yet](/#what-mu-does-not-do-yet). Read that list before you move your evening.

## If you come from one of them

- [Coming from TinyFugue](/other-clients/tinyfugue/)
- [Coming from Atlantis](/other-clients/atlantis/)
- [Coming from Potato](/other-clients/potato/)
