---
title: Coming from Potato
description: "A move from Potato to mu: what you keep, what you gain and what you lose today."
sidebar:
  label: Potato
  order: 4
---

Potato is [a graphical client for Windows, Linux and macOS](https://www.potatomushclient.com/). `mu` runs in a terminal, on macOS on Apple silicon and on Linux. So the move changes how your evening looks. This page tells what stays, what is new and what `mu` does not do yet.

Each statement about Potato links to its source: [the site of Potato](https://www.potatomushclient.com/) or a page of [its help files](https://github.com/potatomushclient/potato/wiki). The sources were read in December 2026.

## What you keep

| You have | In Potato | In `mu` |
|---|---|---|
| A view of its own for pages or for a channel | [Spawn windows](https://github.com/potatomushclient/potato/wiki/Spawns), which an event fills | Streams and outputs. A line rule puts a line into a stream, and an output shows one or more streams. Read [An output for each channel](/guides/layouts/#an-output-for-each-channel) |
| A second place to type | [A second input window](https://github.com/potatomushclient/potato/wiki) | A layout holds up to four editors. Read [Several editors](/guides/layouts/#several-editors) |
| A new connection after a drop | [An automatic reconnect, after a number of seconds that you set](https://github.com/potatomushclient/potato/wiki/ConfigureWorldsConnection) | The server connects again. The wait grows up to a limit, and the world stops after a number of failed attempts. You set both. Read [Connect, keepalive, anti-idle and reconnect](/guides/configuration/#connect-keepalive-anti-idle-and-reconnect) |
| A search in what the game sent and in what you typed | [An output buffer and an input history that you search](https://github.com/potatomushclient/potato/wiki/Features) | Ctrl+F opens [the search view](/guides/client/#the-search-view), and Ctrl+R opens [the history search](/guides/client/#the-history-search) |
| Keys that you set | [Keyboard bindings that you set](https://github.com/potatomushclient/potato/wiki/Features) | [The keys table](/guides/client/#the-keys-table) sets the key of each action of the client |
| An encrypted connection | [SSL for each address of a world](https://github.com/potatomushclient/potato/wiki/ConfigureWorldsBasics) | TLS. For a certificate that signs itself, you write a pin, as [TLS and the pin](/guides/configuration/#tls-and-the-pin) says |
| Text in other alphabets | [Unicode](https://www.potatomushclient.com/) | UTF-8 |

`mu` knows the page and channel lines of TinyMUX, AresMUSH and Evennia. So on such a game, you write no rule for the pages and the channels.

## What you gain

- `mu server` holds the connections. If you quit the client or close the terminal, your characters stay logged in. The page [Stay connected](/tour/#stay-connected) shows it. If the machine of the server sleeps, the games drop. A server on another machine keeps them.
- The journal keeps each line of each world from the first connect, and you start no log. Ctrl+F searches it.
- The journal also keeps what you typed. So the history search shows the same texts in each client, also after a restart.
- Another computer joins the same server with a link and six digits. The guide [Devices on other machines](/guides/devices/) tells how.

## What you lose today

| You have in Potato | In `mu` today |
|---|---|
| [A build for Windows](https://www.potatomushclient.com/) | No build for Windows |
| [Events](https://github.com/potatomushclient/potato/wiki/Events) that color a line, hide it or send an answer | In part. A [line rule](/guides/configuration/#line-rules) colors a line or [the text that it matches](/guides/configuration/#colors-for-a-name-or-a-line). It also puts a line into a stream, also into [a stream that no pane shows](/guides/layouts/#quiet-streams). No rule and no script sends a command for a line of the game |
| [Commands on the keys F2 to F12](https://github.com/potatomushclient/potato/wiki/ConfigureWorldsFCommands) | A key runs an action of the client. With `pane-tab-send` and a text, a key pages the persons of [the tab in front](/guides/layouts/#tabs-of-a-group), such as `"f6" = "pane-tab-send see you"`. No key sends another text of your choice to the game |
| [Macros](https://github.com/potatomushclient/potato/wiki/Macros), and [scripts with `/commands` and Tcl](https://github.com/potatomushclient/potato/wiki/FAQs) | No macro and no Tcl. A [Lua script](/guides/configuration/#lua-scripts) changes, drops or refuses a line that you send |
| [Timers](https://github.com/potatomushclient/potato/wiki/Features) that send a command again and again | No timer for a command of your choice. The nearest thing is the anti-idle line of a world |
| [The Mail Window](https://github.com/potatomushclient/potato/wiki/MailWindow) | No window for the mail of a game. You type the mail commands of the game |
| [The Address Book](https://github.com/potatomushclient/potato/wiki/AddressBook) | No form adds a world. You add a world with `mu world add` in the shell |
| [Logs in a file, also as HTML](https://github.com/potatomushclient/potato/wiki/Logging) | `mu` writes no log file. You read the journal in the client |
| [An upload of a file](https://github.com/potatomushclient/potato/wiki/UploadFile) | No command sends a file |
| [A client for MUSH, MUD and other MU* games](https://www.potatomushclient.com/) | Built-in types for TinyMUX, AresMUSH and Evennia. A game of another kind needs a type that you write, as [Types and extends](/guides/configuration/#types-and-extends) says |

The landing page lists more of [what mu does not do yet](/#what-mu-does-not-do-yet).

## Move your worlds

`mu` does not read the files of Potato. For each world of your Address Book, run `mu world add` one time for each character, with the host, the port and the type of the game:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria
```

If the world used SSL, give the port for TLS and add `--tls`. Without it, the login line goes to the game with no encryption.

On Linux, the server has no place for a password by default, so this command stops. First give the server a place for passwords, as [Secrets and passwords](/guides/secrets/) says.

The page [Your first world](/start/first-world/) goes on from there, with the password and the first connect.
