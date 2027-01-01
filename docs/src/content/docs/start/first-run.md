---
title: First run
description: Start a server with two fake worlds and attach the terminal client.
sidebar:
  order: 2
---

This page starts `mu server` with two fake worlds and attaches `mu client` to it. A fake world is a game that runs inside the server. It needs no network and no account on a real game.

The page [Install](/start/install/) puts `mu` on your `PATH`. The steps below use two terminals.

## Start the server

A fake world takes a name of the form `<game>/<character>` and the name of an environment variable that holds the password. The server reads the password from that variable. It never writes the password to an event or to its log.

In the first terminal, set the two passwords and start the server:

```bash
export ALPHA_PW='s3cret-pw' BETA_PW='s3cret-pw'
mu server \
  --fake-world alpha/aria=env:ALPHA_PW \
  --fake-world beta/bryn=env:BETA_PW
```

When the server is ready, it writes one line to stderr. The line names the socket, for example `mu server: serving the API on /run/user/1000/mu/server.sock (process 4242)`. If `XDG_RUNTIME_DIR` is not set, the socket is in the temporary directory, in `mu-<uid>`.

`--fake-world` is a test flag. It does not show in `mu server --help`.

The server also holds the worlds of the [configuration directory](/guides/configuration/). A configured world with `autoconnect = true` connects at the start. Any other configured world waits for a client to ask it to connect. `mu config reload` also connects a new world with `autoconnect = true`. A fake world cannot have the name of a configured world. If the configuration directory has the world `alpha/aria` or `beta/bryn`, the server stops.

## Attach the client

In the second terminal, start the client:

```bash
mu client
```

`mu` with no verb also starts the client. The client finds the server on the same default socket. If you joined a server on [another machine](/guides/devices/), the client goes to that server instead. To name another socket, give the client a server URL, such as `--server unix:///tmp/mu/s.sock`. If no server answers, the client starts one in the background with only the configured worlds. That server writes its output to `server.log` next to the socket.

Before the screen opens, the client gets its keys, its echo line and its layout from the server. The server picks them for the kind of the client, its OS, its device and its [surface](/guides/client/#the-surfaces-of-a-device). The first client on the machine of the server also makes that machine a device, with the host name as its name. The guide [The client configuration](/guides/client/) describes the server URL, the device name and the client layers.

The world tab row lists the worlds. The current world is in square brackets: `[alpha/aria] beta/bryn`. A world with lines that wait for the server shows their count, for example `(2 waiting)`. The rows below show the lines of the current world. Below them is the pose editor, where you write the text to send. It grows with its text. The last row is the statusline, which shows the current world and its state.

A thin rule lies between each two parts of the screen. To make a pane larger or smaller, drag a rule that lies between two panes. If a drag can move the rule under the mouse, the rule shows in the accent color. The guide [The layout of the client](/guides/layouts/) tells how to change the layout, and the guide [The client configuration](/guides/client/#the-theme) tells how to change the colors.

If the server has no world, the world tab row shows `no worlds`, and the output shows a hint that tells how to add a world.

## Send a line

Type `hello` and press Enter. The screen shows the answer of the fake world, `You say, "hello"`. A line from the system starts with the leader of the theme part `system`, by default 🔌, for example `🔌 connect aria ****`. The sign `▎` in the [status column](/guides/client/#the-status-column) before it shows that the game did not send the line. The server replaced the password with `****`. The page [The client](/start/client/) lists the keys.

## Stop the server

Press Ctrl+C in the first terminal. The server disconnects each world, removes its socket, and exits.

The next page is [Your first world](/start/first-world/). It adds a real game.
