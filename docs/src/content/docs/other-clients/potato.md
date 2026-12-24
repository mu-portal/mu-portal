---
title: Coming from Potato
description: "A move from Potato to mu: what you keep, what you gain and what you lose today."
sidebar:
  label: Potato
  order: 4
---

Potato is a graphical client for Windows, Linux and macOS. `mu` runs in a terminal on macOS and on Linux, so the move changes how your evening looks. This page tells what stays, what is new and what `mu` does not do yet.

Each statement about Potato links to its source: [the site of Potato](https://www.potatomushclient.com/) or a page of [its help files](https://github.com/talvo/potato/wiki). The sources were read in December 2026.

## What you keep

| You have | In Potato | In `mu` |
|---|---|---|
| A view of its own for pages or for a channel | [Spawn windows](https://github.com/talvo/potato/wiki/Spawns), which an event fills | Streams and outputs. A line rule puts a line into a stream, and an output shows one or more streams. Read [An output for each channel](/guides/layouts/#an-output-for-each-channel) |
| A second place to type | [A second input window](https://github.com/talvo/potato/wiki) | A layout holds up to four editors. Read [Several editors](/guides/layouts/#several-editors) |
| A new connection after a drop | [An automatic reconnect, after a number of seconds that you set](https://github.com/talvo/potato/wiki/ConfigureWorldsConnection) | The server connects again, with a longer wait after each attempt. Read [Connect, keepalive, anti-idle and reconnect](/guides/configuration/#connect-keepalive-anti-idle-and-reconnect) |
| A search in what the game sent and in what you typed | [An output buffer and an input history that you search](https://github.com/talvo/potato/wiki/Features) | Ctrl+F opens [the search view](/guides/client/#the-search-view), and Ctrl+R opens [the history search](/guides/client/#the-history-search) |
| Your own keys | [Keyboard bindings that you set](https://github.com/talvo/potato/wiki/Features) | [The keys table](/guides/client/#the-keys-table) sets each key |
| An encrypted connection | [SSL for each address of a world](https://github.com/talvo/potato/wiki/ConfigureWorldsBasics) | TLS, and a pin for one certificate. Read [TLS and the pin](/guides/configuration/#tls-and-the-pin) |
| Text in other alphabets | [Unicode](https://www.potatomushclient.com/) | UTF-8 |

`mu` knows the page and channel lines of TinyMUX, AresMUSH and Evennia. So on such a game, you write no rule for the pages and the channels.

## What you gain

- `mu server` holds the connections. If you quit the client or close the terminal, your characters stay logged in. The page [Stay connected](/tour/#stay-connected) shows it.
- The journal keeps each line of each world, and you start no log first. In Potato, you [start a log](https://github.com/talvo/potato/wiki/Logging).
- The journal also keeps what you typed. So each client shows the same history, also after a restart.
- Another computer joins the same server with a link and six digits. The guide [Devices on other machines](/guides/devices/) tells how.

## What you lose today

| You have in Potato | In `mu` today |
|---|---|
| [A build for Windows](https://www.potatomushclient.com/) | No build for Windows |
| [Events](https://github.com/talvo/potato/wiki/Events) that color a line, hide it or send an answer | Not yet. A [line rule](/guides/configuration/#line-rules) puts a line into a stream. When a line arrives, no rule and no script colors it, hides it or sends a command |
| [Timers](https://github.com/talvo/potato/wiki/Features) that send a command again and again | No timer for a command of your choice. The nearest thing is the anti-idle line of a world |
| [The Mail Window](https://github.com/talvo/potato/wiki/MailWindow) | No window for the mail of a game. You type the mail commands of the game |
| [The Address Book](https://github.com/talvo/potato/wiki/AddressBook) | No form adds a world. You add a world with `mu world add` in the shell |
| [Logs as HTML](https://github.com/talvo/potato/wiki/Logging) | The journal is a file of the server, and `mu` writes no HTML |

## Move your worlds

`mu` does not read the files of Potato. For each world of your Address Book, run `mu world add` one time for each character, with the host, the port and the type of the game:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria
```

The page [Your first world](/start/first-world/) goes on from there, with the password and the first connect.
