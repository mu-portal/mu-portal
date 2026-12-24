---
title: First run
description: Start a server with two fake worlds and attach the terminal client.
sidebar:
  order: 1
---

This guide starts `mu server` with two fake worlds and attaches `mu client` to it. A fake world is a game that runs inside the server. It needs no network and no account on a real game.

## Before you start

Build the binary from the root of the repository:

```bash
mise install
mise run build
```

The binary is `target/local/mu`. On macOS, the task also signs it if your Keychain has a signing identity. A signed build can read all Keychain items of mu, so read the code before you build it. The page [Build and test](/contributing/build/#build-a-mu-to-use) tells how. The steps below use two terminals.

## Start the server

A fake world takes an id of the form `<game>/<character>` and the name of an environment variable that holds the password. The server reads the password from that variable. It never writes the password to an event or to its log.

In the first terminal, set the two passwords and start the server:

```bash
export ALPHA_PW='s3cret-pw' BETA_PW='s3cret-pw'
target/local/mu server \
  --fake-world alpha/aria=env:ALPHA_PW \
  --fake-world beta/bryn=env:BETA_PW
```

The server writes one line to stderr when it serves. The line names the socket, for example `mu server: serving the API on /run/user/1000/mu/server.sock (process 4242)`. If `XDG_RUNTIME_DIR` is not set, the socket is in the temporary directory, in `mu-<uid>`.

`--fake-world` is a test flag. It does not show in `mu server --help`.

The server also holds the worlds of the [configuration directory](../configuration/). A configured world connects at the start if it sets `autoconnect = true`, or when a client asks it to connect. `mu config reload` also connects a new world with `autoconnect = true`. A fake world cannot have the id of a configured world. If the configuration directory has the world `alpha/aria` or `beta/bryn`, the server stops.

## Attach the client

In the second terminal, start the client:

```bash
target/local/mu client
```

`mu` with no verb also starts the client. The client finds the server on the same default socket. If you joined a server on [another machine](/guides/devices/), the client goes to that server instead. To name another socket, give the client a server URL, such as `--server unix:///tmp/mu/s.sock`. If no server answers, the client starts one in the background with only the configured worlds. That server writes its output to `server.log` next to the socket.

Before the screen opens, the client gets its keys, its echo line and its layout from the server. The server picks them for the device name of the client. The default device name is the host name of the machine. The guide [The client configuration](/guides/client/) describes the server URL, the device name and the client layers.

The top row lists the worlds. The current world is in square brackets: `[alpha/aria] beta/bryn`. A world with lines that wait for the server shows their count, for example `(2 waiting)`. The rows below show the lines of the current world. Below them is the pose editor, where you write the text to send. It grows with its text. The last row is the statusline, which shows the current world and its state.

A thin rule lies between each two parts of the screen. To make a pane larger or smaller, drag a rule that lies between two panes. The rule under the mouse shows in the accent color when a drag can move it. The guide [The layout of the client](/guides/layouts/) tells how to change the layout, and the guide [The client configuration](/guides/client/#the-theme) tells how to change the colors.

If the server has no world, the top row shows `no worlds`, and the output shows a hint that tells how to add a world.

## Use the client

| Key | Action |
|---|---|
| Enter | Sends the text of the pose editor to the current world, and returns its lines to the bottom |
| Ctrl+J | Inserts a line break in the pose editor |
| PageUp | Scrolls the lines back by the height of the pane less one row |
| PageDown | Scrolls the lines forward by the height of the pane less one row |
| Alt+Right, Alt+Down | Switches to the next world |
| Alt+Left, Alt+Up | Switches to the world before |
| Alt+1 to Alt+9 | Switches to that world of the top row |
| Up, Down, Ctrl+P, Ctrl+N | Walks through the texts that you sent to the current world. In a pose of more than one line, the key first moves the cursor to the first or the last line |
| Ctrl+R | Searches the texts that you sent to the current world, for the words that you type, in their order. Enter puts the selected text in the pose editor |
| Ctrl+F | Searches the lines of the current world in the journal, also the lines of an earlier day, for the words that you type, in their order. Enter shows the selected line among the lines around it |
| Esc | Dismisses the warning or the error in the alert bar |
| Alt+Home, Alt+End | Scrolls the lines to the oldest line, or back to the bottom |
| Ctrl+C, Ctrl+D | Quits the client when you press the key two times within 2 seconds. The first press shows a hint. The server and its worlds keep running. If lines are not sent yet, the hint also shows their count, and the second press drops them. |

The [input editor decision](/decisions/input-editor/) lists the other keys of the pose editor. The guide [The client configuration](/guides/client/) tells how to change the keys.

A text that starts with `/` is a client command, for example `/world-switch beta/bryn` or `/client-quit`. The command `/help-toggle` lists each command and each key. To send a text that starts with `/` to the game, start it with `//`.

Type `hello` and press Enter. The screen shows `> hello`, and then the answer of the fake world, `You say, "hello"`. A line from the system starts with the leader of the theme part `system`, by default 🔌, for example `🔌 connect aria ****`. The server replaced the password with `****`.

Each step of the mouse wheel scrolls the lines by 3 rows. When the lines do not fit, a scroll bar shows in the last column. If you scroll back, new lines do not move the rows on the screen. If you scroll forward to the newest line, the pane follows new lines again. Each world keeps its own scroll position when you switch worlds.

To copy text, drag over it with the left mouse button. The client shows the selection in reverse. When you release the button, the client sends the text to the clipboard of the terminal with an OSC 52 sequence. A click with no drag clears the selection. Rex takes the copy with no setting, but only from the pane in focus.

The client reads the mouse, so a plain drag does not make a selection of the terminal. In Rex, hold Shift while you drag to select text with the terminal.

When a world that is not the current world gets news, such as a line of the game that an output shows, its tab shows `*` after its id. An [anti-idle line](/guides/configuration/#connect-keepalive-anti-idle-and-reconnect) of the server gives no mark. The mark goes when that world becomes the current world. If you run a client on another screen or device too, the mark also goes there when you read the lines here. The guide [The client configuration](/guides/client/#the-unseen-mark) lists the events that give the mark, and tells when a line counts as seen.

## Stop the server

Press Ctrl+C in the first terminal. The server disconnects each world, removes its socket, and exits.
