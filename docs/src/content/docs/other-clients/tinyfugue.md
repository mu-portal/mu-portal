---
title: Coming from TinyFugue
description: "A move from TinyFugue to mu: what you keep, what you gain and what you lose today."
sidebar:
  label: TinyFugue
  order: 2
---

TinyFugue is a terminal client with a script language. `mu` is a terminal client too, so much of your evening stays the same. This page tells what stays, what is new and what `mu` does not do yet.

Each statement about TinyFugue links to its source: [the site of TinyFugue](https://tinyfugue.sourceforge.net/) or [its manual page](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html). The sources were read in December 2026.

## What you keep

| You have | In TinyFugue | In `mu` |
|---|---|---|
| A terminal with a part to read and a part to type | [Separate panes for your input and for the output of the game](https://tinyfugue.sourceforge.net/) | An output and an editor. The page [The client](/start/client/) shows them |
| Several games at one time | [Each game in a virtual window](https://tinyfugue.sourceforge.net/) | The top row lists your worlds, and Alt+Right goes to the next one |
| Your own keys | [Key bindings that you define](https://tinyfugue.sourceforge.net/) | [The keys table](/guides/client/#the-keys-table) sets each key |
| A history of what you typed and of what the game sent | [A history of both](https://tinyfugue.sourceforge.net/) | Ctrl+R opens [the history search](/guides/client/#the-history-search), and Ctrl+F opens [the search view](/guides/client/#the-search-view) |
| A login with no typing | [An automatic login of a character](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | The server sends the login line. It reads the password from the Keychain of macOS, from 1Password or from an environment variable, as [Secrets and passwords](/guides/secrets/) says |
| An encrypted connection | [SSL](https://tinyfugue.sourceforge.net/) | TLS, and a pin for one certificate. Read [TLS and the pin](/guides/configuration/#tls-and-the-pin) |

## What you gain

- `mu server` holds the connections. If you quit the client or close the terminal, your characters stay logged in. The page [Stay connected](/tour/#stay-connected) shows it.
- The journal keeps each line of each world, and you switch on nothing. In TinyFugue, you [log a session to a file](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html).
- `mu` knows the page and channel lines of TinyMUX, AresMUSH and Evennia, so you write no rule for them. The part [An output for each channel](/guides/layouts/#an-output-for-each-channel) gives each channel a pane of its own.
- Another computer joins the same server with a link and six digits. The guide [Devices on other machines](/guides/devices/) tells how.

## What you lose today

| You have in TinyFugue | In `mu` today |
|---|---|
| [Triggers, hooks, highlights and gags](https://tinyfugue.sourceforge.net/), and [macros](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | Not yet. A [line rule](/guides/configuration/#line-rules) puts a line into a stream. A [Lua script](/guides/configuration/#lua-scripts) changes, drops or refuses a line that you send. When a line arrives, no rule and no script sends a command |
| [Worlds in the file `$HOME/.tfrc`](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | `mu` does not read that file. You add each world again, as the next part shows |
| [A client that also works on Windows](https://tinyfugue.sourceforge.net/) | No build for Windows |

## Move your worlds

For each `/addworld` line of your `.tfrc`, run `mu world add` one time. The id of a world is the name of the game, a `/` and the name of the character. You choose both names:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria
```

The page [Your first world](/start/first-world/) goes on from there, with the password and the first connect.
