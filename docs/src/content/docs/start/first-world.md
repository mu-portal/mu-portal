---
title: Your first world
description: Add one character on a real game, give mu its password, connect, and leave the client while the server stays in the game.
sidebar:
  order: 3
---

This page adds one real game to `mu` and connects to it. A world is one character on one game. Its name has the form `<game>/<character>`, and you choose both names. The name of the game and the name of the character each hold the characters `a` to `z`, `0` to `9` and `-`, and each starts with a letter.

You need the host and the port of the game, and a character on it.

## Add the world

Run `mu world add` with the name, the host, the port and the type of the game. With `--login-name`, also give the name that you log in with:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria
```

If the game has a port for TLS, give that port and add `--tls`. Without TLS, the login line goes to the game with no encryption, so a host on the network path can read the password.

The type tells `mu` what kind of server the game runs:

| The game runs | Type |
|---|---|
| [TinyMUX](/games/tinymux/) | `tinymux` |
| [AresMUSH](/games/aresmush/) | `aresmush` |
| [Evennia](/games/evennia/) | `evennia` |

The page of each kind tells what `mu` does for such a game.

If no server runs, the command starts one in the background, as the client does.

## Give the password

The command asks for the password two times, and it does not show what you type:

```text
password for alpha/aria:
password again:
```

The server stores the password. It never writes the password to a file of `mu`. On macOS, the password goes to the Keychain.

On Linux, the server has no place for a password by default, so the command asks nothing and stops. The guide [Secrets and passwords](/guides/secrets/) tells how to give the server a place for passwords, and how to name a password that you keep in another place with `--secret`.

To try a game before that, leave `--login-name` out. The world then logs in by hand: you type the login line of the game in the client. The server keeps each line that you type in its journal, so the journal then holds that line with your password.

Then the command prints each file that it wrote, and one line for the world:

```text
games/alpha.toml
characters/alpha/aria.toml
alpha/aria: added
```

## Connect

Start the client:

```bash
mu
```

The world tab row shows `[alpha/aria]`, and the statusline shows `alpha/aria | disconnected`. A new world waits until you ask it to connect. Type this command in the pose editor and press Enter:

```text
/world-connect
```

The screen shows the first lines of the game and two lines of the system. For a TinyMUX game, they are:

```text
▎🔌 connected
▎🔌 connect Aria ****
```

The sign `▎` in the [status column](/guides/client/#the-status-column) marks a line that the game did not send. The server sent the login line of the game, and the screen shows `****` in place of the password. The statusline now shows `alpha/aria | connected`. Type a line and press Enter to send it to the game.

## Leave and come back

Press Ctrl+C and then Enter to leave the client. The server stays connected to the game, and it records each line that arrives.

Start `mu` again. The screen shows the lines from before, and after them the lines that came while the client was closed.

To see the state of the server, run `mu server status`. To end the session, type `/world-disconnect` in the client. After each world is disconnected, `mu server stop` stops the server.

## More

To make the world connect each time the server starts, set `autoconnect = true` in its file. The guide [The configuration files](/guides/configuration/) describes each field of a world, and how to remove or rename one.

To add a second character on the same game, run `mu world add` with the new name and no host, port or type.

The next page is [The client](/start/client/).
