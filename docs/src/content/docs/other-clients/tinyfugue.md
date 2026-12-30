---
title: Coming from TinyFugue
description: "A move from TinyFugue to mu: what you keep, what you gain and what you lose today."
sidebar:
  label: TinyFugue
  order: 2
---

TinyFugue is [a terminal client with a script language](https://tinyfugue.sourceforge.net/). `mu` is a terminal client too, so much of your evening stays the same. This page tells what stays, what is new and what `mu` does not do yet.

Each statement about TinyFugue links to its source: [the site of TinyFugue](https://tinyfugue.sourceforge.net/) or [its manual page](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html). The sources were read in December 2026.

These sources describe the original TinyFugue, and its site names a last release of 2007. [TinyFugue Rebirth](https://github.com/ingwarsw/tinyfugue) is a later version by other people. Its page names more features, among them Python, Lua and wide characters. If you use that version, compare this page with its page.

## What you keep

| You have | In TinyFugue | In `mu` |
|---|---|---|
| A terminal with a part to read and a part to type | [Separate panes for your input and for the output of the game](https://tinyfugue.sourceforge.net/) | An output and an editor. The page [The client](/start/client/) shows them |
| Several games at one time | [Each game in a virtual window](https://tinyfugue.sourceforge.net/) | The world tab row lists your worlds. Alt+Down or Alt+Right goes to the next one |
| Keys that you set | [Key bindings that you define](https://tinyfugue.sourceforge.net/) | [The keys table](/guides/client/#the-keys-table) sets the key of each action of the client |
| A history of what you typed and of what the game sent | [A history of both](https://tinyfugue.sourceforge.net/) | Ctrl+R opens [the history search](/guides/client/#the-history-search), and Ctrl+F opens [the search view](/guides/client/#the-search-view) |
| A login with no typing | [An automatic login of a character](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | The server sends the login line. It reads the password from the Keychain of macOS, from 1Password or from an environment variable, as [Secrets and passwords](/guides/secrets/) says |
| An encrypted connection | [SSL](https://tinyfugue.sourceforge.net/) | TLS. For a certificate that signs itself, you write a pin, as [TLS and the pin](/guides/configuration/#tls-and-the-pin) says |

## What you gain

- `mu server` holds the connections. If you quit the client or close the terminal, your characters stay logged in. The page [Stay connected](/tour/#stay-connected) shows it. If the machine of the server sleeps, the games drop. A server on another machine keeps them.
- The journal keeps each line of each world from the first connect, and you start no log. Ctrl+F searches it.
- `mu` knows the page and channel lines of TinyMUX, AresMUSH and Evennia, so you write no rule for them. The layout in [An output for each channel](/guides/layouts/#an-output-for-each-channel) shows the channels in one pane and the pages in another one.
- Another computer joins the same server with a link and six digits. The guide [Devices on other machines](/guides/devices/) tells how.

## What you lose today

| You have in TinyFugue | In `mu` today |
|---|---|
| [Triggers, hooks, highlights and gags](https://tinyfugue.sourceforge.net/), and [macros](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | In part. A [line rule](/guides/configuration/#line-rules) colors a line or [the text that it matches](/guides/configuration/#colors-for-a-name-or-a-line). It also puts a line into a stream, also into [a stream that no pane shows](/guides/layouts/#quiet-streams). A [Lua script](/guides/configuration/#lua-scripts) changes, drops or refuses a line that you send. No rule and no script sends a command for a line of the game |
| [A key that runs a command](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | A key runs an action of the client. With `pane-tab-send` and a text, a key pages the persons of [the tab in front](/guides/layouts/#tabs-of-a-group), such as `"f6" = "pane-tab-send see you"`. No key sends another text of your choice to the game |
| [A command that repeats after a time](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | No timer for a command of your choice. The nearest thing is the anti-idle line of a world |
| [A log of a session in a file](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | `mu` writes no log file. You read the journal in the client |
| [A text file that the client sends to the game](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | No command sends a file |
| [A client for any type of text MUD](https://tinyfugue.sourceforge.net/) | Built-in types for TinyMUX, AresMUSH and Evennia. A game of another kind needs a type that you write, as [Types and extends](/guides/configuration/#types-and-extends) says |
| [Worlds in the file `$HOME/.tfrc`](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) | `mu` does not read that file. You add each world again, as the next part shows |
| [A client that also works on Windows](https://tinyfugue.sourceforge.net/) | No build for Windows. The test versions are for macOS on Apple silicon and for Linux |

The landing page lists more of [what mu does not do yet](/#what-mu-does-not-do-yet).

## Move your worlds

For each [`/addworld` line](https://manpages.ubuntu.com/manpages/focal/man1/tf5.1.html) of your `.tfrc`, run `mu world add` one time. The name of a world is the name of the game, a `/` and the name of the character. You choose both names:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria
```

If the world used SSL, give the port for TLS and add `--tls`. Without it, the login line goes to the game with no encryption.

On Linux, the server has no place for a password by default, so this command stops. First give the server a place for passwords, as [Secrets and passwords](/guides/secrets/) says.

The page [Your first world](/start/first-world/) goes on from there, with the password and the first connect.
