---
title: The client configuration
description: Choose the server and the surface of mu client, and change its keys, its echo line, its tab label and its statusline with the client layers of the server.
sidebar:
  order: 5
---

This guide shows how `mu client` finds its server and how long it waits for it. It shows how to run a client in more than one terminal of a machine. It also shows how to change the keys, the echo line and the tab label of the client, and when the client shows pictures. The guide [Layouts](/guides/layouts/) shows how to change the screen. The echo line is the row that shows each text that you send, after `> `.

The server owns the configuration. The client reads no configuration file. It gets its keys, its echo line, its layout, its tab label, its statusline and its rules for a seen line from the server that it attaches to.

## The server URL

The client finds the server through a URL. The URL has one of two forms, and an optional query can follow each one:

- `unix://`, then the absolute path of the socket of a server on this machine. A space or another special character in the path goes in as a percent escape, such as `%20` for a space.
- `mu://`, then the name of a server on another machine that this device joined, such as `mu://desk`. The guide [Devices on other machines](/guides/devices/) shows how to join a server.

The client takes the URL in this order:

1. The flag `--server <URL>`.
2. The variable `MU_SERVER`. An empty value counts as unset.
3. The joined server, if this device joined one server. If it joined more than one, the client exits with status 1, and the error names each of them. Then give `--server`.
4. `unix://` and the default socket of `mu server`. That socket is `mu/server.sock` under `XDG_RUNTIME_DIR`. If `XDG_RUNTIME_DIR` is not set, the socket is in the directory `mu-<uid>` under the temporary directory.

The verbs `mu config`, `mu layout`, `mu world`, `mu secret`, `mu journal`, `mu device` and `mu surface` take the URL in the same order. The [scope](/guides/devices/#choose-what-a-device-can-do) of the device decides what they can do on a joined server.

The verbs `mu server`, `mu pair`, `mu doctor` and `mu migrate` work only on a server of this machine. They skip step 3, and a URL with `mu://` stops them with status 1.

If this device joined a server and you want the server on this machine, name its socket with `--server`. This example names a socket and a wait of two seconds:

```bash
mu client --server 'unix:///run/user/1000/mu/server.sock?connect_wait=2'
```

The URL cannot hold a user, a password, a port or a fragment. A `unix://` URL cannot hold a host, and its path must be absolute. A `mu://` URL cannot hold a path. Another scheme is also an error. For each of these errors, the client exits with status 1 before it connects, and the error names the URL.

## The wait for a server

The query option `connect_wait` is the longest time, in seconds, that the client waits for a server to answer. The default is 5 for a server on this machine and 15 for a joined server. A fraction such as `0.5` is a valid value. A value of 0 or less, a value under 1 ns, and a value that is not finite are errors. The only query option is `connect_wait`. An unknown option and an option that occurs twice are also errors. Each error names the option, and the exit status is 1.

Before the screen opens, the client lists the worlds, takes its [surface](#the-surfaces-of-a-device) and gets its configuration from the server. All of these steps share the one wait. If nothing listens on the socket, the client starts a server for that socket and waits for it. That server finds its configuration directory from the environment, as `mu server` does. It writes its output to `server.log` next to the socket. If no server answers in time, the client exits with status 1, and the error names the socket and the time.

A client never starts a joined server. If a joined server does not answer in time, the client exits with status 1. If the server does not accept this device, the error says so and names `mu pair` and `mu join`.

If a server listens but the list fails for another reason, the client does not start a second server. It writes the error and exits with status 1.

## The smallest screen

The client draws its layout on a screen of at least 40 columns and 8 rows. On a smaller screen it keeps running, and the first row shows the size that it needs, for example `need 40x8, have 39x24`. The other rows stay empty, and the cursor hides.

When the screen gets smaller than 40 by 8, the client closes an open modal. Arrange mode and a drag of a border end with no save. When the screen is big enough again, a notice says that the screen was too small. A selection of text under way ends, and a key sequence that waits for its next key ends.

While the screen is too small, the client takes only a quit and its answer. Ctrl+C, Ctrl+D, or another single key of the entry `client-quit`, asks on the first row, for example `leave? enter yes, esc no`. If the quit loses a text, the row says so first, for example `1 unsent; leave? enter yes, esc no`. The part [Leave the client](#leave-the-client) tells which keys answer. A key sequence bound to `client-quit` does not run there. Every other key, paste and mouse event does nothing. A paste is lost, so paste again after the screen is big enough. A question that is open stays open when the size of the screen changes. The editor keeps its text, and the output of your worlds keeps arriving. When the screen is big enough again, the client draws its layout with no modal open.

## The loading of the journal

The server keeps the lines of your worlds in a journal. When the client starts, it reads the journal from its oldest line to its newest one. It also reads the whole journal again when the server starts a new journal, and when a changed line rule can move lines to other streams. During that time, the client draws no line. Then it draws its layout one time, with each pane at its bottom. All lines of the journal are in the panes, so you can scroll back to them.

If the journal takes longer than 100 milliseconds to load, the client shows a box with the title `loading the journal`. The box has a progress bar and a count, for example `50 of 200 events`. If the connection to the server is lost, the box shows `disconnected` and the cause, for example `disconnected: the server closed the stream`. The box keeps the first cause of the loss, and the loading continues when the server is back. If the server does not accept your device, the box shows how to repair that, and the loading does not continue. Quit, and follow that text.

While the box shows, the client drops what you type and paste. If it dropped text, a warning says so when the loading ends. The first send from that editor does not go to the world, so you can read the line. Press the key again to send it.

While the journal loads, the client takes only a quit and its answer. A key of the entry `client-quit`, also a key sequence, asks in the box, for example `leave? enter yes, esc no`. The part [Leave the client](#leave-the-client) tells which keys answer. Every other key, paste and mouse event runs nothing. Typed text and a paste are lost, so type them again after the client draws its layout. When the loading ends, a question that is open stays open. When the loading starts and when it ends, the client ends a key sequence that waits for its next key.

If the client layers bind no key to `client-quit`, no key acts while the journal loads. If the server also does not answer, only a signal from another terminal ends the client.

The box takes the parts `modal`, `modal-frame`, `modal-title` and `notice-warning` of the theme. The loaded part of the bar takes `modal-title`, and the rest of the bar takes `modal-frame`.

If the server starts a new journal while you use the client, an open modal closes. Arrange mode and a drag of a border end with no save, and a notice says that the journal loaded again. The editor keeps its text.

If a line rule changed, the journal is the same, so an open modal, arrange mode and a drag of a border stay as they are. No notice shows. Each pane goes to its newest line.

## The drafts

A draft is the text in an editor that you did not send yet. The client saves the draft of each editor in each world on your device. So a draft comes back after you quit the client, after a crash and after a restart of the machine.

The client saves a change within about 1 second, and it saves again when you quit. A crash can lose the text of the last second. When you send the text or delete it, the draft goes. An entry of the history that you did not edit is no draft: the client keeps the text that you typed before it.

A draft belongs to one world and to the name of one editor, such as `editor` or `notes`. When you go to a world for the first time after a start, each editor on the screen gets its newest draft. The cursor is at the end. If you typed text before the draft came, the draft goes first and your text goes on the line below it. A new name of the world does not lose the draft.

An editor that a layout [binds to an output of pages](/guides/layouts/#an-editor-for-the-pages) has one draft for each tab. Its draft also belongs to the persons of the tab, in any order and any case. So a text for Bob comes back on the tab of Bob, and on no other tab. The client loads these drafts when it shows the pane, and [a mark on the tab](#the-label-of-a-bound-editor) shows them before you visit the tab.

Each running client has its own drafts. A second client on the same device, which runs another [surface](#the-surfaces-of-a-device), does not change the drafts of the first one, and its list shows them as `in use`. After a client ends, its drafts are free, and the next client that you start gets them.

These are the limits:

- The drafts stay on the device. Another device does not show them.
- A draft waits if its editor is not in your layout, or if the server does not list its world. It has no limit of time, and the client shows no notice about it. The draft comes back when that world has an editor of that name on the screen. The [list of the drafts](#the-list-of-the-drafts) shows it before that.
- The client does not save a text of more than 1 MiB. A warning then names the editor, and the draft that the client saved before stays.
- The client does not save a text that you type while there is no current world.
- The steps of `editor-undo` do not come back with the draft.

The drafts are in the file `mu/drafts.db` under `XDG_DATA_HOME`. If `XDG_DATA_HOME` is unset, empty or relative, the file is `.local/share/mu/drafts.db` under `HOME`. Only you can read the file. If the client cannot use it, a warning starts with `the drafts are not saved` and gives the reason. If the file does not open, the client keeps each text only until it ends, and it leaves the file as it is. If a save fails, the client tries it again at the next save and when you quit. If the text of an editor is still not saved when you quit, the client writes one line to stderr after its screen closes. The line starts with `mu client: warning:` and gives the reason. The client also writes this line if it cannot remove the draft of an editor that you emptied. That draft can come back at the next start. If the client saves each change of the drafts, it writes no line about them.

If the file opens but the client cannot read a draft in it, a warning says that a stored draft did not load.

### The list of the drafts

The command `/draft-list` opens a list of the drafts on this device. Use it to find a text that you left in another world or in another editor. The list sits next to the editor that has the input focus. It does not show the draft of that editor.

| You run | The list starts with |
|---|---|
| `/draft-list` | The drafts of the current world |
| `/draft-list beta/bryn` | The drafts of `beta/bryn` |
| `/draft-list *` | The drafts of all worlds |

The command has no default key. To open the list while the editor holds a text, press Ctrl+Shift+P for the list of commands, and choose `draft-list` there. You can also bind a key, such as `"alt+d" = "draft-list"` in the table `[keys]` of a client layer.

Each row shows the name of the editor, the age of the draft and the start of its text. The list of all worlds also shows the name of the world. The newest draft is in the last row, next to the search row. Type a part of the text to see only the drafts that match it. These keys act in the list:

| Key | What it does |
|---|---|
| Up, Down | Select another draft |
| Enter | Pull the selected draft into the editor |
| Ctrl+W | Show the next world: the current world, all worlds, then each other world that has a draft |
| Ctrl+X | Ask whether to delete the selected draft |
| Esc | Close the list |

The row of a draft from a bound editor also shows where that draft goes, in the words of [the label](#the-label-of-a-bound-editor), such as `to Bob`. You can pull it only into an editor with the same target in the same world. In another editor, no editor changes, the list stays open, and a warning names the target.

A pull moves the draft. The editor gets the text, and the draft now belongs to this editor and the current world. If the editor held a text, that text stays a draft, and the list shows it. So you can pull it back. If the draft came from another editor of this client, that editor is empty after the pull.

A delete needs two keys. After Ctrl+X, the row says `Enter deletes this:`. Press Enter to delete the draft. Any other key keeps it. A deleted draft does not come back. If another client changed the draft after the list opened, the draft stays, and the list shows its new text.

A row with `in use` is a draft of another running client. You cannot pull it or delete it until that client ends.

## Leave the client

Press Ctrl+C or Ctrl+D to leave the client. The client does not end at once. It opens the confirm box, a box with the title `leave the client?` in the middle of the screen:

- Enter or Space ends the client. The server and its worlds keep running.
- Esc closes the box, and each editor keeps its text.
- Every other key, a second Ctrl+C, a paste and the mouse do nothing. So a key that you hold down or press two times does not end the client.

If the quit loses a text, the box says so above the row of the keys:

| Row | What the quit loses |
|---|---|
| `2 lines not sent yet are dropped` | The lines that you sent and that the server does not have yet. A part of a send that did not go yet counts too |
| `unsaved drafts are lost` | The text of an editor that the client could not save as a [draft](#the-drafts), or a text that you typed with no world |

The rows change while the box is open. If the last line that waits goes to the server, its row goes away. With no such row, the quit loses nothing, because your drafts come back at the next start.

When the box opens, an open modal closes, and it does not open again after Esc. Arrange mode stays on, but a quit does not save the layout.

The command `/client-quit`, also from the list of commands, does not ask if the quit loses nothing. Then the client ends at once. If the quit loses a text, the command opens the same box.

The part [The keys of the confirm box](#the-keys-of-the-confirm-box) tells how to change the keys that answer.

## A fault in the client

The client does its work in separate tasks, such as each call to the server and each wait of its own. If one of these tasks panics, the client stops at once. It begins no new frame and acts on no other key. A frame that it began before the panic can still show on the main screen. A panic is a fault in the client. The client exits with status 1. The last line on stderr names the call, for example `mu client: the send call panicked`. For a task that is no call, the line is `mu client: a task of the client panicked`. The server keeps each session. When you start `mu client` again, it shows the output of your worlds.

## The device name

The device is the machine that the client runs on. The client does not say which device it is, because the server knows it from the connection:

- A client on the socket of the server is a client of the host. Two clients there run on the same device, and each one runs a surface of its own. So the second one needs the name of a surface.
- A client on another machine is the device that proved its key at the [pairing](/guides/devices/).

The server gives each device an id that never changes, and uses it to find the settings of the device. The name is for you, and `mu device rename` changes it. The guide [Devices on other machines](/guides/devices/#the-names) tells where the first name comes from.

A device name has 1 to 64 characters. Each character is `a` to `z`, `0` to `9`, `-`, `_` or `.`. If a verb gets another name, it exits with status 1, and the error names it.

## The surfaces of a device

A surface is one running client of a device, with a name, a layout and a current world of its own. With more than one surface, each terminal of a machine can show another screen.

`mu client` runs the surface `default` of the device. To run a second client on the same machine, give its surface a name. For example, the first terminal shows the game, and the second one shows only the channels:

```bash
# The first terminal
mu client

# The second terminal
mu client --surface chat
```

The second terminal first shows the layout of the device. The first one shows it too, unless you chose another layout there. The part [A second screen](/guides/layouts/#a-second-screen) of the guide about layouts shows how to give it a layout with only some streams.

The first start with a new name makes the surface, and a notice says `new surface chat`. So if you see this notice for a name that you used before, look for a typing error in the name. The server keeps the surface after you leave the client.

At the next start with the same name, two things come back:

- The current world. If the server does not list that world any more, the client starts with the first world. A new surface also starts with the first world.
- The layout that you chose in that client. A command such as [`/layout-use`](/guides/layouts/#change-the-layout-in-the-client) changes the layout of its own surface, and no other one. A surface with no layout of its own shows the layout of the device.

The surfaces share the worlds, the history and the unseen marks. A line that you saw on one surface counts as seen on each other one.

The name of a surface follows the rules of a [device name](#the-device-name). Two surfaces of one device cannot have the same name, but two devices can each have a surface `chat`. If the name after `--surface` is not a good name, the client exits with status 1.

### A surface in use

One client runs a surface at a time. If a client already runs the surface, a second client exits with status 1 and this message:

```text
the surface default is in use on this device. Start another one with mu client --surface <name>
```

The first client goes on. Put a name of your choice in the place of `<name>`, or leave the first client. The surface is free as soon as its client ends, also if somebody killed it. If the network of a client on another machine fails, its surface can stay in use for about 15 seconds.

A client keeps its surface when the server restarts. If a client loses its connection, another client can take the surface before the first one connects again. The first client then ends with status 1 and the same message, and its unsent text stays as [drafts](#the-drafts).

### A client with no surface

Two kinds of client run with no surface:

- A client on a device with the [scope](/guides/devices/#choose-what-a-device-can-do) `read`. You can start it in any number of terminals.
- A client on the host, while the server cannot read the file of its devices. The part [The files](/guides/devices/#the-files) of the guide about devices tells what to do.

Such a client starts with the first world and the layout of the device. It cannot choose another layout, and a warning says that it runs no surface. With `--surface`, it exits with status 1 and gives the reason.

### List and change the surfaces

`mu surface` lists and changes the surfaces of all devices. On another machine, the device needs the scope `owner`.

| Command | Result |
|---|---|
| `mu surface list` | One line for each surface |
| `mu surface show <name>` | The line of one surface, and its settings |
| `mu surface rename <old> <new>` | Gives a surface another name, also while a client runs it. The surface keeps its layout and its current world |
| `mu surface edit <name>` | Opens the settings of a surface in your editor |
| `mu surface get <name> <field>` | The value that a client of the surface has for one field |
| `mu surface set <name> <field> <value>` | Sets one field in the settings of a surface |
| `mu surface unset <name> <field>` | Removes one field from the settings of a surface |
| `mu surface remove <name>` | Removes a surface and its settings. The verb asks one question, and `--yes` skips it. A surface in use stays |

```text
$ mu surface list
desk#chat       attached                    beta/bryn
desk#default    last used 2026-12-22 21:40  alpha/aria
laptop#default  not attached                -
```

The first column is the name of the device, then `#`, then the name of the surface. After it comes `attached` while a client runs the surface, or else the time of the last use, or `not attached` if the server does not know that time. The last column is the current world, and a `-` shows that the surface has none.

For a surface of the device where you type the command, the name of the surface is enough, such as `chat`. For a surface of another device, type both names, such as `mu surface rename laptop#chat side`.

With `--json`, `list` and `show` print the same values for a program, with the ids of the device and of the surface. `mu surface show --json` adds the settings.

You can also rename or remove the surface `default`. The next `mu client` with no `--surface` then makes a new surface `default`. Your read positions stay after a remove, so no world gets its `*` back.

## The client layers

The client configuration is in the directory `clients/` in the configuration directory of the server. The guide [The configuration files](/guides/configuration/) tells where that directory is. Each file in `clients/` is a layer. A layer is a file that sets some fields for some clients. Each layer is optional:

| Layer | Applies to |
|---|---|
| `clients/global.toml` | Every client |
| `clients/kinds/<kind>.toml` | Each client of one kind. The only kind is `tui`, the terminal client |
| `clients/os/<os>.toml` | Each client on one OS: `macos` or `linux` |
| `clients/devices/<id>.toml` | Each client on the device with that id |
| `clients/surfaces/<device id>/<surface id>.toml` | The client that runs the surface with that id |

The last two layers are the settings of one device and the settings of one [surface](#the-surfaces-of-a-device). `mu device edit <name>` and `mu surface edit <name>` open them in your editor, so you do not need an id. `mu device set` and `mu surface set` change one field with no editor. The guide [Devices on other machines](/guides/devices/#change-the-settings-of-a-device) describes how these verbs save, and how you name a field.

The layers merge in this order, from first to last: the defaults, the global layer, the kind, the OS, the device and the surface. A field takes its value from the last layer that sets it. The tables `[keys]`, `[keys.modal]`, `[keys.completion]`, `[keys.arrange]` and `[keys.confirm]` merge key by key. So a later layer replaces the binding of each key that it names, and keeps the other bindings.

```toml
# clients/global.toml
echo = "show"

[keys]
"alt+n" = "world-next"
```

```toml
# the settings of the device laptop
[keys]
"alt+n" = "none"
```

A layer holds only these fields:

| Field | Meaning |
|---|---|
| `echo` | `show`, `dim` or `hide`. The default is `dim` |
| `game-blink` | `true` or `false`. With `true`, text blinks when the game asks for it. With `false`, it keeps its color and its other attributes and does not blink. The default is `false`. A change acts on the lines that come after it |
| `layout` | The name of the layout of the screen. The default is `default` |
| `[tabs]` | The table of the tab label, with the field `label` |
| `[statusline]` | The table of the statusline, with the lists `left` and `right` |
| `[seen]` | The table of the [rules for a seen line](#when-a-line-counts-as-seen), with the fields `idle-minutes` and `terminal-focus` |
| `[notify]` | The table of the [notifications](#notifications), with the fields `notice`, `bell` and `desktop` |
| `[time-dividers]` | The table of the [time dividers](#time-dividers), with the fields `date` and `reconnect` |
| `[editor-counts]` | The table of the [counts of an editor](#the-counts-of-an-editor), with the fields `show` and `labels` |
| `[editor-target]` | The table of the [words of a bound editor](#the-label-of-a-bound-editor), with the fields `label`, `new-page`, `no-target` and `draft-mark` |
| `[world-layouts]` | A table from a world name or a game name to the name of a layout |
| `[theme]` | A table of the style of each part of the chrome |
| `[keys]` | A table from a key name to the name of an entry, to an entry with an argument, or to `none` |
| `[keys.modal]` | The same kind of table, for the keys of a modal |
| `[keys.completion]` | The same kind of table, for the keys of the completion menu |
| `[keys.arrange]` | The same kind of table, for the keys of arrange mode |
| `[keys.confirm]` | The same kind of table, for the keys that answer the confirm box |

The guide [The layout of the client](/guides/layouts/) describes `layout` and `[world-layouts]`.

The server reads the layers at its start. If you change a layer while the server runs, run `mu config reload`. Each attached client gets the new configuration with no restart.

## The status column

The first column of each output is the status column. The text of a game starts in the second column, and nothing that a game sends reaches the first one. So the status column tells you what the text of a row cannot:

| Sign | What it means |
|---|---|
| `▎` | mu wrote this line, or you sent it. The game did not send it. This sign is the source bar |
| `�` | The game sent this line, and the client left one or more hidden characters out of it |
| none | The game sent this line, and the client left no hidden character out of it |

Each row of a line has the sign of its line. The source bar shows on the lines of a connect and a disconnect, on each notice, on the echo of a line that you sent, and on a line that mu sent to keep a connection open. It also shows on each [time divider](#time-dividers).

A game can copy the words, the emoji and the colors of a line of mu. For example, it can send `🔌 connected`, or a line that asks for your password. Only the source bar in the first column shows that a line comes from mu. A `▎` in the second column or after it is text of the game.

A hidden character changes how a line reads and does not show. An example is a character that turns the direction of the text around, so that a word reads backwards. The client leaves such characters out, shows the rest of the line and puts `�` in the status column. A `�` in the text itself has another meaning: it takes the place of one character that the client cannot show.

The status column does not say that a line of a game is true. A game can still send any words, pretend to be another player, and copy the line of another game. In an output of several worlds, a long line of a game can hold a false `beta/bryn: ` where one of its rows starts. A line that a script of the server adds has no source bar, because it shows like a line of the game. The alert bar has no source bar, because only mu draws it. It covers the whole top row of the lines of its pane, also the status column.

If you drag over the text to copy it, the copy never holds a sign of the status column. A drag that starts in the status column starts at the first character of the row. The part `source-bar` of [the theme](#the-theme) sets the style of both signs. No setting changes the signs or hides them. A few terminals are set to draw such signs two columns wide. There, the text of a row with a sign shows one column further right. The [search view](#the-search-view) has a status column too.

## Time dividers

A time divider is a row that the client draws above a line of an output. It shows that time went by between that line and the line above it:

```text
The lamp goes out.
── Sat 26 Dec · reconnected 09:41, away 13 h ─────────
🔌 connected
```

A time divider shows in two cases:

- The line has another date than the line above it. The row shows the new date. It shows the year only if the year changed.
- The connection of the world was lost for 5 minutes or more between the two lines. The row shows when the world connected again, and how long it was away. If the world lost its connection more than one time between the two lines, the row shows the last connect and the sum of the times.

If both are true, one row shows both. If the world connected on another day than the day of the line, the row shows that day before the time. The dates and the times are in the time zone of the machine of the client.

The time away has one unit, rounded down: `min`, `h` or `d`. If the server of `mu` stopped without a clean end, the journal holds no time of the loss. The time away then counts from the last event that shows that the world was connected.

Each output compares only the lines that it shows, and so does each tab of a group. So two outputs can show their time dividers above different lines. In an output with `worlds`, a reconnect starts with the name of its world, such as `alpha/aria reconnected 09:41`.

If the pane is too narrow for the words, the client first leaves out the time away, and then the reconnect of a row that also has a date.

A time divider is no line. It scrolls with the lines, but the journal does not hold it, the search does not find it, and a copy of the text leaves it out.

The table `[time-dividers]` turns each kind off:

```toml
# clients/global.toml
[time-dividers]
date = false
```

| Field | Meaning |
|---|---|
| `date` | With `true`, a new date shows. This is the default. With `false`, it does not |
| `reconnect` | With `true`, a reconnect shows. This is the default. With `false`, it does not |

The part `time-divider` of [the theme](#the-theme) sets the style of the row.

## The echo line

The echo line is in the stream `sent`. The output `main` does not show it, and the layout `default` shows it in no pane. To see the echo line, add an output for `sent` to the layout, for example with the command `/block-place output as sent right of main`. The guide [Layouts](/guides/layouts/#quiet-streams) shows how.

With `show`, the echo line has the normal style. With `dim`, it has the dim style. With `hide`, the client shows no echo line. The game can still show your text in its own words, such as `You say, "hello"`.

## Links

The client marks each URL in a line of an output as a link, and your terminal opens the link. In Ghostty and Rex on macOS, hold Cmd and click the URL. The terminal then opens it in your browser. If a URL covers more than one row, a click on any of its rows opens the whole URL. A [picture](#pictures) is a link to its URL too.

The client itself opens no link and starts no program. A click without Cmd does the same on a link as on other text. If your terminal does not support links, the URL still shows with the style of a link, and you can copy it with the mouse.

Only a URL that starts with `http://` or `https://` is a link. An e-mail address, a name such as `example.com` and a URL with a control character stay plain text. A URL also stays plain text if it does not end in the first 8 KiB of a line, or if its encoded form is longer than 1,900 bytes. In that form, a letter such as `é` takes 6 bytes.

A game can show one address in the text and hide another one behind it. The client drops such a link of a game, so a link always opens the URL that you see.

A link has an underline and a color. If the game gives the text a color, the text keeps it. To change the style, set the part `link` of [the theme](#the-theme):

```toml
# clients/global.toml
[theme.link]
fg = "bright-blue"
underline = false
```

## Pictures

The client can show a picture whose URL stands in a game line. The picture comes under the line.

Your terminal must support the kitty graphics protocol with Unicode placeholders, as kitty and Ghostty do. The client asks the terminal at its start. In any other terminal, the client shows only the text of the line, and it asks for no picture.

Pictures are off until you turn them on, because the host of a picture then sees the network address of your server. The guide [The configuration files](/guides/configuration/#pictures) shows the setting and tells what to think about first.

A URL counts if it starts with `https://`, its path ends in `.png`, `.jpg`, `.jpeg`, `.gif` or `.webp`, and it has no user name, no password and no other port. The client shows the first 4 such URLs of a line. Of a moving picture, it shows the first frame.

Until the picture comes, its row shows the URL. The client asks for a picture only when its row is on the screen. A picture takes at most 40 columns and 20 rows. If you copy a picture with the mouse, you get its URL.

If the row starts with `no picture`, the client could not show the picture. The row then gives the reason and the URL, for example:

```text
no picture, the host answered with the status 404: https://example.com/map.png
```

If the reason can pass, such as a host that does not answer, the client asks again when the row is on the screen at least a minute later. For any other reason, such as an address in a private network, it does not ask again while it remembers the failure. If the reason is `the terminal refused it`, the text in the parentheses is the error of your terminal.

The terminal holds at most 64 pictures of the client. If more are on the screen, the other rows show their URL. If you scroll back to an older picture, its row can show the URL until the picture comes again.

## The tab label

The field `label` of the table `[tabs]` sets the text of each world tab. The default is `{world}`, which is the world name. A label has 1 to 64 characters.

```toml
# clients/global.toml
[tabs]
label = "{number}:{character}"
```

| Field | Value |
|---|---|
| `{world}` | The world name |
| `{game}` | The part of the name before the `/` |
| `{character}` | The part of the name after the `/` |
| `{number}` | The place of the world in the tabs, from 1 |

Write `{{` for the character `{`, and `}}` for the character `}`. The client keeps its marks around the label. The marks are square brackets for the current world, `*` for unseen lines, and the count of the sends that wait.

To switch to a world with the mouse, click its tab. The client switches when you release the button. If you release it anywhere else than on the same tab, the client keeps the current world.

### The unseen mark

A world that is not the current world gets `*` after its label for news that you did not see. The mark goes when the world becomes the current world, or when you see the news on another client. These events give the mark:

- A line of the game that an output of the layout of the world shows, in a stream that is not quiet.
- A prompt with visible text that an output of the world shows, in a stream that is not quiet. An [output of a set of worlds](/guides/layouts/#an-output-of-a-set-of-worlds) shows no prompt, so it does not count for a prompt.
- A line that a script records for you, as a custom event or an echo event, that such an output shows.
- The drop of a live connection, whatever the layout shows.
- A text that the server gives back, so that it waits in the editor of its world.

Other events give no mark: a connect, a login, a failed attempt to reconnect, a message such as GMCP, a script error, a prompt with no visible text, the echo of a text that you send, and an anti-idle line. A line that you see in an output of a set of worlds gives no mark either, because it counts as seen. A disconnect that you ask for also marks its world, because the event does not say who asked for it. The guide [Layouts](/guides/layouts/#quiet-streams) tells how a quiet stream stops the mark.

### When a line counts as seen

Your clients share what you saw. If you read a world on one client, its `*` goes on each other client within about two seconds. A client that starts again does not mark what you read before.

A line counts as seen when all of these are true:

- A pane holds the line and shows its newest row. A pane that you scrolled back does not count. A pane behind another one of its stack does not count, and neither does a pane that the search view covers.
- The terminal window has the focus, so your keys go to it.
- You used the client in the last 10 minutes. A key, a mouse action, a paste and the return to the window are a use.

So a line in the current world can give `*` on your other clients, because you were away from this one. When you come back and press a key, each line on the screen counts as seen, and the mark goes.

The table `[seen]` changes the last two rules:

```toml
# the settings of the device tablet
[seen]
idle-minutes = 30
terminal-focus = true
```

| Field | Meaning |
|---|---|
| `idle-minutes` | How many minutes after your last use a line still counts as seen, from 0 to 1440. The default is 10. With 0, the time since your last use does not matter |
| `terminal-focus` | With `true`, a line counts only while the terminal window has the focus. This is the default. With `false`, the focus of the window does not matter |

A terminal that does not report its focus counts as a window with the focus. tmux reports it only with this line in `tmux.conf`:

```text
set -g focus-events on
```

Rex on macOS reports a change to another tab or app, but not a change to another session of Rex. After such a change, new lines count as seen until the idle time ends. A smaller `idle-minutes` makes that time shorter.

Some cases can surprise you:

- If you visit a world and no pane shows the unseen line, the `*` goes on this client only. Your other clients keep it, and so does this client after a restart.
- A tab of persons counts no line as seen. The tab `all` of the same pane does.
- A line that your layout hides counts as seen when you see a later line of the same stream.
- A device with the scope `read` marks nothing as seen on your other clients.

The decision [Presence](/decisions/presence/) gives the reasons.

## The statusline

The block `statusline` shows one row of segments about the current world. A layout must hold the block, as the built-in layout `default` does. The table `[statusline]` picks the segments of the left side and of the right side.

```toml
# clients/global.toml
[statusline]
left = ["world", "state", "notice"]
right = ["idle"]
```

| Segment | Value |
|---|---|
| `world` | The world name |
| `state` | `connecting`, `connected`, `disconnected` or `reconnecting` |
| `connected` | The time since the world connected, while it is connected |
| `idle` | The time since the last send to the world from any client |
| `typed` | The count of characters in the editor with the input focus |
| `notice` | The newest info notice that is not a reply, for 5 seconds |

The defaults are `left = ["world", "state", "notice"]` and `right = ["idle"]`. A segment with no value does not show. A time shows as `M:SS` under one hour, and as `H:MM:SS` from one hour. A layer that sets one list replaces the whole list of an earlier layer, and keeps the other list.

If the two sides do not fit in the row, the right side shows in full and the left side is cut. With no current world, the row shows `no world`. If a side lists `notice`, the notice follows after ` | `, such as `no world | 💬 no change of one line gives this screen`.

## The counts of an editor

While an [editor](/glossary/#editor) holds text, it shows the counts of that text on a line between two panes:

```text
The lamp goes out.
─────────────────────────────────────────────────────────────────
hello world
───────────────────── 11 chars · 2 words · 1 line · <1% of 1 MiB ─
```

The counts sit at the right end of the line below the editor, inside the columns of the editor. If no line is below the editor, they sit on the line above it. An editor with neither line shows none. If one line is below one editor and above a second editor in the same columns, it shows the counts of the upper editor. An empty editor shows none, and arrange mode shows none.

| Count | What it is |
|---|---|
| `chars` | The characters of the text, with each line break. An emoji can count as more than one character |
| `words` | The groups of characters between spaces, tabs and line breaks |
| `lines` | The lines that your line breaks make. A line that wraps on the screen is one line |
| `limit` | The size of the text in bytes, as a part of 1 MiB, rounded down |

The client saves no [draft](#the-drafts) of a text that is larger than 1 MiB. For such a text, `over 1 MiB, not saved` takes the place of the `limit` count. It shows also if `show` does not list `limit`.

If the editor is too narrow, the client first leaves out the lines, then the words, then the limit. For a text over 1 MiB, it leaves out the characters in place of the limit. If no form fits, the line stays plain.

The table `[editor-counts]` picks the counts and their labels:

```toml
# clients/global.toml
[editor-counts]
show = ["chars", "limit"]
labels = "letters"
```

| Field | Meaning |
|---|---|
| `show` | The counts that show, in this order. The default is `["chars", "words", "lines", "limit"]`. With `[]`, no editor shows a count |
| `labels` | `words` gives `11 chars · 2 words`, `letters` gives `11c · 2w`, and `none` gives `11 · 2`. The default is `words`. With `letters` and `none`, the limit is the percent alone |

A layer that sets one field keeps the other field of an earlier layer. A layer that sets `show` replaces the whole list.

The parts `editor-count` and `editor-count-over` of [the theme](#the-theme) set the style of the counts. With no field, the counts have the style of the line. Above 1 MiB, they have the style of `notice-warning`.

## The label of a bound editor

An editor that a layout [binds to an output of pages](/guides/layouts/#an-editor-for-the-pages) shows where its text goes, at the left end of the line below it:

```text
yes, one moment
─ to Bob ─────────────────────── 15 chars · 3 words · 1 line · <1% of 1 MiB ─
```

The label sits one cell from the left end of the line below the editor. A bound editor at the bottom edge of the screen gets one more row, with a line for the label. The label takes its columns before the [counts](#the-counts-of-an-editor) do. Arrange mode shows no label.

A bound editor holds one text for each tab. When you put another tab in front, the editor shows the text of that tab. While a tab that is not in front has a text that you did not send, the title row shows a mark after its name, which is `~` by default:

```text
[pages] | [Joe] Bob~
```

The part `tab-draft` of [the theme](#the-theme) sets the style of the mark. Its fields add to the style of the name of the tab, and the built-in theme sets none.

For a tab of several persons that does not fit, the label names the first person and counts the others, such as `to Bartholomew+2`. A label that still does not fit ends with `…`.

The parts `editor-target` and `editor-target-open` of [the theme](#the-theme) set the style of the label. `editor-target` is for a person or a group, and `editor-target-open` is for the tab `all` and for no target.

The table `[editor-target]` sets the words:

```toml
# clients/global.toml
[editor-target]
label = "> {tab}"
draft-mark = "✎"
```

| Field | Meaning |
|---|---|
| `label` | The label with the tab of a person in front. It holds `{tab}` one time, for the name of the tab. `{{` gives `{`. The default is `to {tab}` |
| `new-page` | The label with the tab `all` in front. The default is `no target · name=text starts a page` |
| `no-target` | The label of an editor with no target. The default is `no target` |
| `draft-mark` | The mark after the name of a tab whose editor holds text that you did not send. The default is `~`. With `""`, no tab has a mark |

Each field has at most 64 characters and no control character. A layer that sets one field keeps the other fields of an earlier layer.

## Notices

A notice is a line from the client about the client itself, such as a refused send or a bad command. Each notice has a level:

| Level | Use | Leader |
|---|---|---|
| info | A fact, such as the list of the layouts | 💬 |
| warning | A thing that did not happen, such as an unknown command | 🔶 |
| error | A thing that failed and needs you, such as a failed list | ⛔ |

A system line is a line about a world, such as a connect or a disconnect. It has the leader 🔌. The table `[theme]` sets the style and the leader of each level, and of the system line.

Each notice goes to the block `notices` of its world. If the layout has no block `notices`, the notice goes to `main`. The notice of a [notification](#notifications) is an exception: it goes only to an output that names the stream `notices`. A notice also shows in one more place, by its level:

- An info notice shows in the segment `notice` of the statusline for 5 seconds. A reply to a command, such as the list of `/layout-list`, does not show there.
- A warning shows in the alert bar for 10 seconds.
- An error shows in the alert bar until you dismiss it, or until a newer warning or error of its world replaces it.

The alert bar is one row over the top row of the lines of the pane of the world, which is `main` in a layout with `main`. The guide [The layout of the client](/guides/layouts/#a-second-screen) names that pane for a layout with no `main`. It shows the leader and the text in reverse, cut to the width of the pane. It moves no pane. The alert bar and the statusline notice show only while their world is the current world. The notice of a [notification](#notifications) is an exception: it shows in the statusline with each current world. A notice of no world shows with each current world.

Each world keeps its own warning or error, and the client keeps one more for no world. A newer warning or error replaces only the one of its own world. With a current world, the alert bar shows the newer of the notice of that world and the notice of no world. A warning of one world never hides an error of another world.

Press Esc to dismiss the notice in the alert bar. If that notice hid an older one, the older notice then shows, and a second Esc dismisses it. The text stays in the block of the notices, and the editor keeps its text. With no alert bar, Esc does nothing. If a modal is open, the first Esc closes the modal, and a second Esc dismisses the notice in the alert bar. The entry is `alert-dismiss`, so a layer can bind it to another key. In arrange mode, Esc keeps its meaning of that mode.

If the server starts again, the client puts each kept notice back in its block once. The alert bar and the statusline notice do not come back.

## Notifications

A notification tells you about a new line of a game that you did not see. A line notifies you only if a line rule with the action `notify` matches it. The guide [The configuration files](/guides/configuration/#a-notification-for-a-line) shows how to write such a rule. The rule names one or more of these ways:

| Way | What the client does |
|---|---|
| `notice` | It shows the name of the world and the text in the segment `notice` of the statusline for 5 seconds, whichever world is the current one. If an output of the world names the stream `notices`, the text also shows there as an info notice |
| `bell` | It rings the bell of the terminal one time. Your terminal decides what you hear or see |
| `desktop` | It asks the terminal to show a notification of your desktop, with the name of the world and the text |

For `notice`, the client puts the text only into an output whose table `show` names `notices`, or that has the name `notices` and no `show`. So an output `main` that shows each stream does not show the line of the game two times.

### When a notification shows

The client waits 2 seconds after the line arrives. If the line [counts as seen](#when-a-line-counts-as-seen) by then, no notification shows. So you get none for a pane that you look at, and none for a line that you read on another device. While the client loads the journal, it waits until the load ends.

After a notification of a world, the next one of that world shows 10 seconds later at the earliest. It then stands for each line that you did not see since. It has the text of the newest line and the count of the other lines, such as `Bob pages: hi (+3 more)`, and it uses the ways of all these lines. Each world has its own 10 seconds.

The text has no colors, and the client cuts it at 200 characters.

Each client that runs decides on its own. If you are away from two devices with a client, both notify you. A client that is not connected when the line arrives does not notify you later.

### Turn a way off

The table `[notify]` turns a way off. Each field is `true` or `false`, and the default of each is `true`. To turn a way off on one device only, set the field in the settings of that device:

```toml
# the settings of the device laptop
[notify]
bell = false
```

If a rule names only ways that are off, its lines do not notify you on that device.

### What the terminal must do

For `desktop`, the client writes a sequence to the terminal, and the terminal shows the notification. At the start, the client asks the terminal whether it knows the sequence OSC 99. If the terminal says so within 500 milliseconds, the client uses OSC 99. Otherwise, it uses OSC 9. The documents of these terminals name the sequences:

| Terminal | OSC 99 | OSC 9 |
|---|---|---|
| [kitty](https://sw.kovidgoyal.net/kitty/desktop-notifications/) | Yes | Yes |
| [foot](https://manpages.debian.org/unstable/foot/foot-ctlseqs.7.en.html) | Yes | Yes |
| [Ghostty](https://ghostty.org/docs/vt/osc/9) | No | Yes |
| [iTerm2](https://iterm2.com/documentation-escape-codes.html) | No | Yes |
| [WezTerm](https://wezterm.org/escape-sequences.html) | No | Yes |

A terminal that knows neither sequence shows nothing, and the client cannot find that out. Your terminal or your desktop can also block notifications in its own settings.

tmux does not pass the notification of the desktop on, but it takes the bell. So if you use tmux, add `bell` to `notify` in your rule.

### If no notification shows

- Run `mu world match` with `--notify` on the line, to see whether a rule gives it a way. The guide [The configuration files](/guides/configuration/#try-the-rules) shows an example.
- Run `mu config show`, to see whether `[notify]` turns the way off.
- Make sure that the line did not count as seen. A terminal that does not report its focus counts as a window with the focus. So a line in a pane that you can see counts as seen until the idle time ends, which is 10 minutes by default.
- In tmux, set `focus-events` as [When a line counts as seen](#when-a-line-counts-as-seen) shows, so that the client learns that you left.
- Rex on macOS does not report a change to another session of Rex. After such a change, a smaller `idle-minutes` in `[seen]` lets the notifications start sooner.

## Help and the list of commands

The help and the list of commands are one view in two layouts. The view is a modal: a box that the client draws in the middle of the screen, over the panes. The panes keep their place under it, and the lines of the worlds still arrive.

- Press F1, or run `/help-toggle`, to open the help. The help is for reading. It lists each entry of the client under its group, such as Editor, History or Layouts. The heading of a group is a rule with its name, and an empty row separates two groups. Each row shows the name and the argument of the entry, its keys, and what it does. Enter opens the page of the entry and runs nothing.
- Press Ctrl+Shift+P, or run `/commands-toggle`, to open the list of commands. It lists each entry in one flat list, with no keys column. Enter runs the selected entry, as its command does. So `client-quit` from the list asks only if the quit loses a text.

The same key closes its layout, and the other key changes the layout. The view keeps its size while it is open, so a filter does not make it smaller. In arrange mode, F1 does nothing, and Ctrl+Shift+P picks as `p` does, unless `[keys.arrange]` binds it to `none`.

### The filter

The first row of the view is the filter row. Type to filter the entries. The filter is a list of words. An entry matches if its name holds each word as one piece, in the order of the filter, so `wor nex` finds `world-next`. An entry also matches if its name with its description after it holds the words in that way. Scattered letters do not match, so `fcsnx` finds nothing. The view marks the characters that match. An entry whose name matches comes first: a name equal to the filter, then each name that starts with it, then each other name. The entries that match only with their description come after them. A paste adds its first line to the filter. Backspace removes the last character. The editor keeps its text while the view is open.

A letter that `[keys.modal]` binds runs its entry and does not go to the filter. With no match, the view shows one row that says so.

### The selection and the detail area

One row is selected. Up, Down, PageUp, PageDown, Home, End and the mouse wheel move the selection, and the view scrolls to keep it in view. If the rows do not fit on the screen, the bottom row of the frame shows the rows in view as `<first>-<last>/<count>`.

The detail area at the bottom of the view shows the selected entry: its keys, or `no key`, then its full description. A screen with too few rows has no detail area.

### The page of an entry

In the help, Enter opens the page of the selected entry. The title of the view changes to the name of the entry. The page shows the name and the argument, then `group` and the group of the entry, then `keys` and its keys or `no key`. Then the full description follows, wrapped. The last row shows the key that goes back, such as `esc · back`.

On the page, the moves and typed text do nothing. Esc goes back to the help, with its filter and its selection. F1 closes the view, and Ctrl+Shift+P changes to the list of commands with the same filter.

### The argument step

In the list of commands, Enter on an entry that takes an argument opens the argument step. The title of the view changes to the name of the entry. For a world, a block or a layout, the step lists the names that you can give, and the typed text filters them. Enter runs the entry with the selected name. With no selected name, Enter runs the entry with the typed text. An entry whose argument is required does not run with no text. Esc goes back to the list of commands.

### The keys of the view

| Key | What it does |
|---|---|
| Esc | Leave the page or the argument step, or close the view |
| Enter | Open the page of the selected entry in the help, or run it in the list of commands |
| Backspace | Remove the last character of the filter |
| Up, Down | Move the selection by one row |
| PageUp, PageDown | Move the selection by one page |
| Home, End | Move the selection to the first or the last row |
| F1 | Close the help, or change to the help |
| Ctrl+Shift+P | Close the list of commands, or change to it |
| Ctrl+C, Ctrl+D | Close the view, and ask whether to [leave the client](#leave-the-client) |

The table `[keys.modal]` changes these keys. A mouse click does nothing.

## Completion of a command

A command is a line that starts with `/`, such as `/world-switch beta/bryn`. While you type a command, the client can complete the name and the argument. The word under the cursor is the name, or the argument if the cursor is after the name. A name matches the entries that run as a command. An argument matches the worlds, the block names of the layout in use, or the layout names, as the entry takes. The client matches and ranks them as the list of commands does. A name equal to the word comes first, then each name that starts with the word, then each name that holds it at another place. Scattered letters do not match, so `/wcn` does not find `world-connect`.

### The ghost text

If you stop typing for 250 ms, the editor shows the best match after the cursor in gray text. This ghost text is not part of the text of the editor, and Enter does not send it. If the match starts with the word, the ghost text is the rest of the match. Otherwise it is an arrow and the match, such as `/isconn → disconnect`. The ghost text needs the cursor at the end of a text of one line, and 2 or more characters in the word. The next key hides it.

If the name is the whole name of an entry and you typed no argument, the editor shows at once the argument and the description of the entry. For example, `/world-switch ` shows `<world>  switch to a world by its name or its place`. An argument in angle brackets is required, and an argument in square brackets is optional.

### Tab and Shift+Tab

- Tab puts the best match in place of the word. If the ghost text shows a match, Tab takes that match. After a name whose entry takes an argument, Tab adds one space. For an empty argument, Tab takes the first value. If nothing matches, the text does not change.
- Shift+Tab shows the next match as the ghost text at once. After the last match, it shows the first again. Tab then takes the match that the ghost text shows.

Elsewhere, Tab does what it does with no binding. That is a text with no command and no [list of names](#the-names-of-players) at the cursor, or a command with no name such as `/` alone. Tab then adds spaces to the next column that is a multiple of 4. One Ctrl+Z takes back a completion.

### The completion menu

Press Ctrl+Space to open the completion menu. It is a modal next to the editor that lists at most 8 matches of the word, best first, with the first match selected. Its title is `command` for commands, the kind of the argument for values, such as `world`, and `name` for players. With no match, it shows `no match`. The menu needs a name of at least 1 character, so Ctrl+Space on `/` alone does nothing. The menu sits above the editor. If its frame and one row do not fit there, it sits below the editor. If they fit in neither place, Ctrl+Space does nothing. The frame and one row need 3 columns and 3 rows. If a resize leaves an open menu no room, the menu closes, and the editor keeps its text. If more matches exist than rows fit, the bottom row of the frame shows the rows in view. The panes outside the menu keep their look.

While the menu is open, the table `[keys.completion]` binds its keys:

- Tab and Shift+Tab move the selection.
- Enter puts the selected match in place of the word and closes the menu. It does not run the command.
- Esc and Ctrl+Space close the menu and keep the text.
- Backspace deletes the character before the cursor of the editor.

A printable character goes to the editor, and the menu lists the matches of the new word. A paste closes the menu and goes to the editor. Up, Left and the other keys of the editor close the menu, then act as they do with no menu. A key that `[keys]` binds to `editor-send` or `editor-send-lines` only closes the menu, so the menu never sends a line. If an edit leaves no command and no list of names, the menu closes. The section [The keys of the completion menu](#the-keys-of-the-completion-menu) tells how to change these keys.

The part `completion-ghost` of the theme sets the style of the ghost text and of the argument hint.

### The names of players

The client also completes the names of players in a line for the game, such as `page bo`. The ghost text, Tab, Shift+Tab and the menu work as in a command.

A list of names is the text after a name command and a space, up to the first `=`. The name commands come from the current world. On a TinyMUX world, they are `p`, `page`, `w` and `whisper`. The [table of names](/guides/configuration/#the-names-of-players) changes them. A list with a double quote has no completion.

The client learns a name in three ways:

- A line from the game shows a page or a whisper. The client learns the sender.
- You send a page or a whisper. The client learns each name in its list.
- The game lists its players. The client learns each name in the list.

mu asks the game for that list after a login. To ask again, use `/players-refresh`, or `/players-refresh <world>` for another world. [The list of the players](/guides/configuration/#the-list-of-the-players) tells how to set it up.

Each world has its own list of at most 1,000 names. The names that you paged or whispered with come first, then the names that only the list of the game gave, each group with the newest first. The own character is not in it. A new client reads the journal of the server, so it knows the same names.

A match starts with the word in any case. With no word, such as after `page `, each name matches. The menu and Tab leave out the names that the line already holds.

With no comma in the list, spaces split the names. So after a name with a space, Tab adds a comma, as in `page Jo Ann,=hi`. The scripts of the built-in types read this form. In a list with no comma, the client does not offer a name with a space after another name, or before two or more names. Type a comma after the first name to get it.

## The history search

Press Ctrl+R to search the texts and commands that you sent in the current world. The search is a modal with the title `History`, as wide as the screen and next to the editor. It shows at most 10 texts at a time, with the newest at the bottom. A text that you sent several times shows once. A password that you typed as a line shows too, so take care when others can see your screen. The search is not a command, but you can also open it from the list of commands.

The server keeps the texts and the commands that you typed in each world, in its journal. So each client has the same history, also after you start a client again or the server restarts. A text comes back as you typed it: a text of two lines keeps its line break, and `//me waves` keeps both slashes. A text that you type in another client joins the history of the world as its newest text, also while the search is open. A journal that an older server wrote holds only the lines that went to the game, so the history then holds those lines.

An editor that a layout [binds to an output of pages](/guides/layouts/#an-editor-for-the-pages) has its own history for each tab. Up, Down and the history search in it take only the texts that you sent or ran for that tab. An editor with no binding does not offer those texts. A text that a bound editor holds with no target goes into no history. The journal keeps with each text the persons of its tab, so the histories come back after a restart and reach your other clients. An older server does not keep them, and a text of a bound editor then joins the history of the editors with no binding.

The last row of the search is the search row. If the editor holds one line, the search starts with that line as the search text. Otherwise the search text is empty. The text of the editor stays in the editor.

### What matches

Type to narrow the list. The search text is a list of words. A text matches if it holds each word as one piece, in the order of the search text. So `page bob` finds `page ann and bob`, but `bob page` does not find it. Scattered letters do not match, so `pgb` does not find `page bob`.

The best match is at the bottom, and the selection starts there. The texts that match rank in this order, from the best to the last:

1. A text equal to the search text.
2. A text that starts with the search text.
3. Each other text. A word at the start of a word of the text counts more than a word in its middle.

The newer of two equal matches is nearer to the bottom. The search reads the whole text, with every line of a pose.

The search ignores case, unless the search text holds an uppercase letter. An accent counts, so `cafe` does not find `café`.

### The rows

Each text takes one row. A line break shows as `⏎`, and a tab shows as a space. A text that is too long for the row ends with `…`. If more texts match than fit, the bottom row of the frame shows the rows in view.

### The keys of the search

| Key | What it does |
|---|---|
| Enter | Put the selected text in the editor and close the search. It sends nothing |
| Esc | Close the search. The editor keeps its text and its cursor |
| Up, Down, the mouse wheel | Move the selection by one row |
| Ctrl+R | Move the selection up by one row |
| PageUp, PageDown | Move the selection by one page |
| Home, End | Move the selection to the first or the last row |
| Backspace | Remove the last character of the search text |

After Enter, the cursor is at the end of the text. Up and Down then walk through the history from that text. Down after the newest text brings back the text that the editor held before the search. If you opened the search during a walk with Up or Down, it brings back the text from before that walk. A text of the walk that you changed is then lost.

A paste adds its first line to the search text. The section [The keys of a modal](#the-keys-of-a-modal) tells how to change these keys.

The search sits above the editor. If its frame, one text and the search row do not fit there, it sits below the editor. They need 4 rows. If they fit in neither place, Ctrl+R does nothing. If a resize leaves an open search no room, the search closes, and the editor keeps its text. The search also closes if its world leaves the list of worlds.

## The search view

Press Ctrl+F to read and search the lines of the current world. The view reads the journal of the server. So it also shows a line of an earlier day, and a line that the pane does not hold anymore. The command `/search-open` opens the view too. A text after the command is the search text, as in `/search-open dragon cave`. You can also open the view from the list of commands. With no current world, the view does not open, and the client shows a warning.

The search view is a modal with the title `Search`, as wide as the screen. It shows the lines of the world in the order of the journal, with the oldest at the top. The newest line is in the last row, and the selection starts there. Each line of the game shows with the colors of the game and with the wrap of the pane. The [styles of the line rules](/guides/configuration/#colors-for-a-name-or-a-line) do not show there. A line that you sent starts with `> ` and has the source bar `▎` in [the status column](#the-status-column) on its left. A line of the game that starts with `> ` has no source bar. A line of the game with hidden characters has the sign `�` there. The pane of the world does not scroll, and the text of the editor stays in the editor.

The top row of the frame shows the world, the kinds of line, and the date and the time of the selected line, such as `Search: alpha/aria, all lines, 2026-11-29 21:14`. The time is in the time zone of your computer. While the client waits for the first lines, the view shows `loading`. If the world has no line of the kinds of the view, the view shows `no line`.

### How to find a line

The last row inside the frame is the search row. With an empty search text, it shows `type to find`. Type to find a line. The view hides no line. It shows each line of the world, and it marks the characters that match in each line that it shows.

After each change of the search text, the view selects the newest line that matches and that is not newer than the selected line. No key starts the find. If the view does not hold that line, it reads the journal for it, so a find reaches each line of the journal. With `/search-open dragon cave`, the view opens on the newest line that matches.

Enter goes to the next older match, and Ctrl+P does the same. Ctrl+N goes to the next newer match. While a find runs, the bottom row of the frame shows `searching`. If a find gives no line, the selection stays, and the bottom row shows `no older match` or `no newer match`. With an empty search text, these keys do nothing.

The search text is a list of words. A line matches if it holds each word as one piece, in the order of the search text. So `drag cav` finds `The dragon enters the cave.`, but `cav drag` does not find it. Scattered letters do not match. The search ignores case, unless the search text holds an uppercase letter. An accent counts, so `cafe` does not find `café`. The search text holds at most 1024 bytes, and the view drops what does not fit.

The search reads the text as the game sent it, with its hidden characters. So it can miss a word that has a hidden character inside it. For example, a line can show `gold` with the sign `�` in the status column, and the search text `gold` does not find it.

### The kinds of line

Tab changes the kinds of line that the view shows: all lines, then the lines of the game, then the IC lines, then the lines that you sent, then all lines again. An IC line is a line that is in character. The IC lines leave out the pages, the channel lines, the text of a login and the answers to your commands, such as the reply of `WHO`. They also leave out the lines that a pattern of `quote.exclude` or a line rule names. The section [IC lines](/guides/configuration/#ic-lines) tells how mu finds them and how to change that. A change also acts on the older lines. If you miss a line, press Tab until the view shows the `game lines`, which hold each line of the game.

After Tab, the view selects the newest line of the new kinds that is not newer than the line that was selected. The search text stays. The top row of the frame shows `all lines`, `game lines`, `IC lines` or `sent lines`.

### Older and newer lines

When the view opens, it loads the 100 newest lines. When the selection reaches the oldest loaded line, the view loads 100 older lines. Down on the newest loaded line asks the journal for 100 newer lines. So a line that comes while the view is open shows only after you move down from the newest line. The view holds at most 1000 lines. If it loads more, it drops lines of the other side.

### The keys of the search view

| Key | What it does |
|---|---|
| Enter, Ctrl+P | Go to the next older match |
| Ctrl+N | Go to the next newer match |
| Esc | Close the search view. With an open range, it drops the range. In the review step, it goes back to the lines |
| Up, Down, the mouse wheel | Move the selection by one line |
| PageUp, PageDown | Move the selection by one page |
| Home, End | Move the selection to the first or the last loaded line |
| Tab | Change the kinds of line |
| Ctrl+T | Mark the selected line, or remove its mark. In the review step, drop the selected row |
| Ctrl+R | Start a range at the selected line, or keep the open range |
| Alt+Enter, Ctrl+Enter | Show the review step of a quote |
| Backspace | Remove the last character of the search text |

The section [A quote of the log](#a-quote-of-the-log) tells what the marks, the range and the review step do. A paste adds its first line to the search text. The section [The keys of a modal](#the-keys-of-a-modal) tells how to change these keys.

The view sits above the editor and takes each row there. If its frame, one line and the search row do not fit there, it sits below the editor. They need 4 rows. If they fit in neither place, Ctrl+F does nothing. If a resize leaves an open view no room, the view closes, and the editor keeps its text. The view also closes when another world becomes the current world, and when the server starts a new journal. The next view starts with an empty search text, with all lines and with no marked line.

If the server does not answer a call of the view, the client shows a warning that starts with `the search failed:`. The view shows it too: in the bottom row of its frame, or as the one row of a view with no line. The view keeps its lines and its selection, and the client does not try again by itself. The next find, the next change of the kinds and the next move that needs more lines call the server again.

## A quote of the log

A quote sends lines of the log of a world back to the game. For example, a player comes late to a scene, and you send the last poses again so that the player can read them. You mark the lines in the search view, you read what goes in the review step, and then you send them.

### How to mark lines

Run `/search-quote-open`, or press Ctrl+G, then S, then Q. The search view opens on the IC lines of the current world. So it leaves out the lines that are not part of the scene, such as a page or the reply of `WHO`. A text after the command is the search text, as in `/search-quote-open dragon`. You can also mark lines in a view that Ctrl+F opened.

Ctrl+T marks the selected line, and Ctrl+T on a marked line removes its mark. Only a line of the game takes a mark. A marked line shows in the style of the theme part `modal-marked`, and the bottom row of the frame shows the count, such as `3 marked`. The marks stay while the view is open. They also stay for a line that the view no longer shows, and through a find or a change of the kinds. The pane of the world shows no mark. When the view closes, the client drops each mark.

### How to mark a range

To mark several lines in a row, use a range. Go to the first line and press Ctrl+R. Then move the selection. Each line of the game from the start of the range to the selected line shows as marked, and a line that you sent stays out. The range can go up or down from its start, and it shrinks when you move back. Press Ctrl+R again to keep these lines as marks.

A find and a change of the kinds also keep an open range as marks. While a range is open, Ctrl+T does nothing. Esc drops the range and leaves the other marks as they are.

A quote holds at most 1000 lines. If a key gives more than 1000 marked lines, it does nothing else, and the client gives the warning `a quote holds at most 1000 lines`.

The search view covers the alert bar. So you see a warning of a mark or of a quote only after you close the view. The block of the notices also holds it.

### The review step

Press Alt+Enter or Ctrl+Enter to see what goes to the game. An open range first becomes marks. If no line is marked, the key does nothing else, and the client gives the warning `no line is marked`. Otherwise the view shows the review step, with the title `Quote`. It shows the marked lines and no other line, with the oldest at the top. Each line shows with its whole text, with its wrap and with no color of the game, because a quote sends plain text.

A world can have a header and a footer for a quote, such as `--- replay starts ---`. They tell the other players where the quote starts and ends. The review step shows the header above the lines and the footer below them, in another color. Each one goes to the game as a send of its own, with the prefix before it. The section [Quotes of the log](/guides/configuration/#quotes-of-the-log) tells how to set them.

To leave a line out, select it and press Ctrl+T. The line leaves the quote and loses its mark. The next newer line is then selected, or the next older one if no newer line is left. If you drop the last line, the view shows its lines again with no mark. Ctrl+T also drops the header or the footer, for this quote only. To get the header and the footer back, press Esc and then Alt+Enter. To get a line back, press Esc, mark the line again and press Alt+Enter.

The top row of the frame shows the world and the count of the lines that go. Then it shows the count of the sends and the wait between two sends. The header and the footer count as one line and one send each. An example is `Quote: alpha/aria, 12 lines, 2 sends, wait 1000 ms`. A line with only white space does not always go, so the count of the lines can be below the count of the marks. The section [Quotes of the log](/guides/configuration/#quotes-of-the-log) tells how the configuration of a world joins lines into one send and sets the wait.

The last row inside the frame holds the prefix, the text that stands before each send. It starts as the prefix of the world, such as `@emit `. With an empty prefix, the row shows `no prefix`. Typed text and a paste add to the prefix, and Backspace removes its last character. The prefix holds at most 64 characters and no control character. The counts of the top row follow each change. The client keeps your prefix until the search view closes.

:::caution
A prefix such as `@emit ` makes the game evaluate the text after it. Other players wrote the lines of the log. The escape table of the world keeps the game from running code in a quoted line. If you type a prefix that evaluates its text on a world with no escape table, the game runs that code as your character.
:::

Enter sends the quote, and the view closes. If the client does not take the quote, the review step stays open with its lines and its prefix, and the client gives a warning that says why. For example, a world takes one send at a time. Esc goes back to the lines of the view, with the same search text and the same selected line. The lines that the quote still has keep their marks. In the review step, the keys of the range, of the kinds and of the finds do nothing.

### During a send

A quote goes as a paced send: the client sends several texts to one world, one after the other. The lines go as plain text, in the order of the journal, each one time. The client sends the first text. It sends each next text after the server took the text before it and the wait passed. While the send runs, the world tab row shows `(sending 2/5)` after the world. The first number is the text that is with the server or goes next, and the second number is the count of the texts.

A world has one send of this kind at a time. A line that you type for that world during the send waits for its end, and the world tab row counts it, as in `[alpha/aria] (sending 2/5) (1 waiting)`. When the send ends, the lines that you typed go in the order of their typing. A line for another world goes at once, and a command runs at once. The texts of a quote do not go into the history of the world, and a text that starts with `/` does not run as a command.

To stop a send, run `/editor-send-stop` in its world, or press Ctrl+G, then E, then S. The texts that did not go yet do not go, and the client gives a notice with the counts, such as `the send stopped: 2 of 5 sent`. The lines that you typed then go. With no send in that world, `/editor-send-stop` gives a warning. A quit during a send drops the texts that did not go yet, so the confirm box counts them with the lines that wait to be sent.

The send also stops if the server refuses a text, and if the connection to the server ends. The client then gives a warning with the same counts and the reason. If you leave the client during a send, the rest of the send does not go. The client does not send it at its next start.

## The scroll of a pane

Each output pane keeps its own scroll position. A step of the mouse wheel scrolls the pane under the pointer, and its pane tab row counts as a part of it. In a stack, the block in front scrolls. In a block with tabs, the tab in front scrolls. Over a part of the screen that is no output pane, such as the editor, the wheel scrolls the default pane of the scroll keys, which the next paragraph describes.

The scroll keys are the keys of the group Scroll, such as PageUp and PageDown. They scroll one output pane. By default, that is the [pane of the world](/guides/layouts/#a-second-screen). If another output is in front of `main` in the same stack, the scroll keys scroll that output, because it is the one that you see. If the screen has no room for the pane of the world, they scroll the first output pane on the screen.

To scroll another pane with the keys, press Alt+S. The scroll keys then go to the next output pane, in the order from left to right and from top to bottom, and after the last pane to the first one. While a pane other than the default pane has the scroll keys, the name in its pane tab row shows in reverse. The keys that you type still go to the editor. The client keeps the name of the block that you chose until you press Alt+S again, also after a switch of the world. It keeps one name for all worlds. If you rename that block, the choice goes to the new name. If arrange mode ends before you save the rename, the block gets its old name back, and the choice goes back with it. If the layout of another world has a block with the old name, the default pane has the scroll keys there. If you give the chosen name to another block, the choice ends, and the end of arrange mode does not bring it back. The step of a pane tab with Alt+period or Alt+comma takes the pane with the scroll keys too, if that pane has the tabs of a group. On a screen with one output pane, Alt+S changes nothing. If the screen does not show that block, the default pane has the scroll keys until the block shows again.

If you scroll a pane back, new lines do not move its rows. If a new line arrives below them, the last cell of the scroll bar shows `↓`. The mark goes when the pane is at its bottom again. A scroll bar of one row has no room for the mark.

When you press Enter, the pane of the world returns to its bottom, and each other pane keeps its place. A scroll command that you type, such as `/scroll-page-up`, moves only the pane that it scrolls.

## The theme

The chrome is the part of the screen that is not text of a game. It holds the tabs, the rules between panes, the pane tab rows and the statusline. It also holds the hint with no world, the lines of the client, the time dividers, the counts of the editors and the modal. The table `[theme]` sets the style of each part of the chrome. The lines of a game keep their own colors. Only `link`, `modal-backdrop`, `arrange-content` and `arrange-drop` add to them.

The theme cannot color a name or a line of a game. A line rule does that, in the output panes only. The section [Colors for a name or a line](/guides/configuration/#colors-for-a-name-or-a-line) tells how.

```toml
# clients/global.toml
[theme.tab-focus]
fg = "green"
underline = true
```

| Part | Where it shows |
|---|---|
| `tab` | A tab of a world |
| `tab-focus` | The tab of the current world |
| `tab-unseen` | The tab of a world with lines that you did not see |
| `rule` | A rule between two panes |
| `rule-active` | The rule under the mouse, and the rule that you drag |
| `title` | A name in a pane tab row |
| `title-front` | The name of the block in front of a stack |
| `title-scroll` | The name in the pane tab row of a pane that has the scroll keys, if it is not the default pane |
| `world-tab-row` | Each cell of the [world tab row](/glossary/#world-tab-row). The names in the row add their fields to it |
| `pane-tab-row` | Each cell of the [pane tab row](/glossary/#pane-tab-row) of each output pane. The names in the row add their fields to it |
| `scroll-unseen` | The mark `↓` in the scroll bar of a pane with newer lines below |
| `source-bar` | The signs `▎` and `�` in [the status column](#the-status-column) of an output and of the search view |
| `link` | Each cell of a [link](#links) in a line of an output. A color or an attribute of the line stays |
| `time-divider` | Each cell of a [time divider](#time-dividers), except the sign in the status column |
| `editor-count` | The [counts of an editor](#the-counts-of-an-editor). Its fields add to the style of the line |
| `editor-count-over` | The counts of a text over 1 MiB. Its fields add to the style of `notice-warning` |
| `editor-target` | The [label of a bound editor](#the-label-of-a-bound-editor) with a person or a group in front. Its fields add to the style of the line |
| `editor-target-open` | The label with the tab `all` or no target. Its fields add to the style of `notice-info` |
| `tab-draft` | The mark of [a tab with unsent text](#the-label-of-a-bound-editor). Its fields add to the style of the name of the tab |
| `statusline` | Each cell of the statusline. A notice in it adds its fields to it |
| `hint` | The hint when the server has no world |
| `notice-info` | A notice of the level info |
| `notice-warning` | A notice of the level warning, and the rows under the count in the box that shows while the journal loads |
| `notice-error` | A notice of the level error |
| `system` | An event of the system, and a credential that you sent |
| `modal` | A line of a modal, such as the help, and the count in the box that shows while the journal loads |
| `modal-frame` | The frame of a modal and of the box that shows while the journal loads, and the empty part of its bar |
| `modal-title` | The title of a modal and of the box that shows while the journal loads, on the top row of its frame, and the filled part of its bar |
| `modal-backdrop` | Each cell outside an open modal. Its fields add to the style of the cell |
| `modal-heading` | The name of a group in the help |
| `modal-key` | The keys of an entry in the help and in the detail area |
| `modal-match` | Each character that matches the filter or the search text. Its fields add to the style of the cell |
| `modal-selected` | The selected row, also in the completion menu, the history search, the search view and the list of the drafts. Its fields add to the style of each cell of the row |
| `modal-marked` | A marked row of the search view. Its fields add to the style of each cell of the row, under the style of `modal-selected` |
| `modal-filter` | The text `type to filter` in an empty filter row or search row, the labels `group` and `keys` on the page of an entry, the sign `⏎` in the history search, the search view and the list of the drafts, and the header and the footer of a quote in the review step |
| `modal-name` | The name of an entry, a value of the argument step, and the name of the editor in the list of the drafts |
| `modal-argument` | The text of the argument of an entry, such as `[world]`, and the name of the world in the list of the drafts |
| `modal-description` | The description of an entry, and the age of a draft in the list of the drafts |
| `completion-ghost` | The suggestion of completion and the hint of an argument, after the cursor of the editor |
| `arrange-pane-1` to `arrange-pane-6` | The frame and the mark of a pane in arrange mode. The first pane takes `arrange-pane-1`, the second `arrange-pane-2`, and the seventh `arrange-pane-1` again. If a pane touches an earlier pane with the same part, it takes the next free part |
| `arrange-badge` | A mark in the small form, which is a badge, the label of the last row of arrange mode, and the rows `shows` and `omits` of the picked output. Its fields add to the style of the pane |
| `arrange-picked` | The mark of the picked block. Its fields add to the style of its pane |
| `arrange-content` | Each cell of text of a pane while arrange mode is on. Its fields add to the style of the cell |
| `arrange-drop` | The part of a pane where the picked block lands. Its fields add to the style of each cell |
| `arrange-touch` | An arrow or a stack point of arrange mode. Its fields add to the style of the pane |
| `arrange-touch-active` | The arrow or the stack point under the mouse. Its fields add to the style of the pane |
| `arrange-row` | The last row of arrange mode, and the row of the streams that no pane shows |
| `arrange-key` | A key name in those two rows. Its fields add to the style of `arrange-row` |

The table of a part holds any of these fields:

| Field | Value |
|---|---|
| `fg` | The color of the text |
| `bg` | The color behind the text |
| `bold`, `dim`, `italic`, `underline`, `reverse` | `true` or `false` |
| `underline-color` | The color of the underline. If no part of a cell sets it, the underline has the color of the text. The field turns on no underline |
| `leader` | The text in front of each line of the part. Only `notice-info`, `notice-warning`, `notice-error` and `system` take it. |

A leader is a string of at most 4 graphemes with no control character. A grapheme is one character as you see it, such as a letter, an emoji or a flag. A line of the part starts with the leader and one space, and the text follows. If the leader is `""`, the line shows its text alone:

```toml
# clients/global.toml
[theme.notice-warning]
leader = "!!"
```

A color is one of these values:

- `default`: the color of the terminal.
- A name of the 16 colors: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan` or `white`. Each of these names also takes the prefix `bright-`, such as `bright-cyan`.
- An integer from 0 to 255: that color of the 256-color table.
- `#` and six hexadecimal digits, in either case, such as `#61afef`: a 24-bit color.

Each field merges apart, as each other field of a layer does. So a later layer changes only the fields that it names. An unknown part, an unknown field, a bad color, an attribute that is not `true` or `false`, and a bad leader make the layer bad. A leader is bad if it is not a string, if it holds more than 4 graphemes or a control character, or if its part takes no leader. The notice names the file and the path of the field, such as `theme.tab.blink`.

The built-in theme sets a background color on three kinds of row only: the world tab row, each pane tab row and the statusline. Its values are:

| Part | Values |
|---|---|
| `tab` | `fg = "#a89d8d"` |
| `tab-focus` | `fg = "#61afef"`, `bold = true` |
| `tab-unseen` | `fg = "#e5c07b"`, `bold = true` |
| `rule` | `fg = "#5c6370"` |
| `rule-active` | `fg = "#61afef"`, `bold = true` |
| `title` | `fg = "#a89d8d"` |
| `title-front` | `fg = "#61afef"`, `bold = true` |
| `title-scroll` | `fg = "#61afef"`, `bold = true`, `reverse = true` |
| `world-tab-row` | `fg = "#a89d8d"`, `bg = "#342c42"` |
| `pane-tab-row` | `fg = "#a89d8d"`, `bg = "#342c42"`, `underline = true`, `underline-color = "#5c6370"` |
| `scroll-unseen` | `fg = "#e5c07b"`, `bold = true` |
| `source-bar` | `fg = "#c678dd"` |
| `link` | `fg = "#56b6c2"`, `underline = true` |
| `time-divider` | `fg = "#7f848e"` |
| `editor-count` | No field, so the counts look like the line |
| `editor-count-over` | No field, so the counts look like a warning |
| `editor-target` | No field, so the label looks like the line |
| `editor-target-open` | No field, so the label looks like an info notice |
| `tab-draft` | No field, so the mark looks like the name of its tab |
| `statusline` | `fg = "#9da5b4"`, `bg = "#342c42"` |
| `hint` | `fg = "#7f848e"`, `italic = true` |
| `notice-info` | `fg = "#61afef"`, `leader = "💬"` |
| `notice-warning` | `fg = "#e5c07b"`, `leader = "🔶"` |
| `notice-error` | `fg = "#e06c75"`, `bold = true`, `leader = "⛔"` |
| `system` | `fg = "#7f848e"`, `leader = "🔌"` |
| `modal` | `fg = "#9da5b4"` |
| `modal-frame` | `fg = "#61afef"` |
| `modal-title` | `fg = "#61afef"`, `bold = true` |
| `modal-backdrop` | No field, so the panes under a modal look as they do with no modal |
| `modal-heading` | `fg = "#c678dd"`, `bold = true` |
| `modal-key` | `fg = "#e5c07b"` |
| `modal-match` | `fg = "#61afef"`, `bold = true` |
| `modal-selected` | `reverse = true` |
| `modal-marked` | `fg = "#e5c07b"`, `bold = true` |
| `modal-filter` | `fg = "#5c6370"` |
| `modal-name` | `fg = "#abb2bf"`, `bold = true` |
| `modal-argument` | `fg = "#5c6370"` |
| `modal-description` | `fg = "#7f848e"` |
| `completion-ghost` | `fg = "#5c6370"` |
| `arrange-pane-1` | `fg = "#61afef"` |
| `arrange-pane-2` | `fg = "#e5c07b"` |
| `arrange-pane-3` | `fg = "#c678dd"` |
| `arrange-pane-4` | `fg = "#98c379"` |
| `arrange-pane-5` | `fg = "#56b6c2"` |
| `arrange-pane-6` | `fg = "#e06c75"` |
| `arrange-badge` | `bold = true`, `reverse = true` |
| `arrange-picked` | `bold = true`, `reverse = true` |
| `arrange-content` | `dim = true` |
| `arrange-drop` | `reverse = true` |
| `arrange-touch` | `bold = true` |
| `arrange-touch-active` | `bold = true`, `reverse = true` |
| `arrange-row` | `fg = "#9da5b4"` |
| `arrange-key` | `fg = "#e5c07b"` |

The world tab row, each pane tab row and the statusline are the lowest layer. Each name, notice, badge and touch point in such a row draws on top and changes only the fields that its part sets. So the background of the row shows behind a name that sets no `bg`. If a name sets `bg = "default"`, the background of the terminal shows there. This layer gives the world tab row another background, and it removes the line under each pane tab row:

```toml
# clients/global.toml
[theme.world-tab-row]
bg = "#202830"

[theme.pane-tab-row]
underline = false
```

To give the line another color, set `underline-color` on `pane-tab-row`. A terminal that does not know a color for an underline can draw the line in the color of the text. If such a terminal draws the row wrong, set `underline-color = "default"`, and the client sends it no color for the line.

To dim the panes under a modal, set `dim` on `modal-backdrop`:

```toml
# clients/global.toml
[theme.modal-backdrop]
dim = true
```

In arrange mode, a part of a pane gives the color of its frame and of its mark. The other arrange parts add fields to that color. So this layer makes the first pane green, and it underlines each badge where the built-in theme reverses it:

```toml
# clients/global.toml
[theme.arrange-pane-1]
fg = "green"

[theme.arrange-badge]
reverse = false
underline = true
```

Each built-in leader is an emoji that the terminal draws in two columns. The client needs no special font for them.

`mu config show` prints each field of the theme with the layer that set it.

The client needs a terminal with 256 colors or more. The built-in theme and the colors of the panes in arrange mode rely on that, and a terminal with fewer colors is not supported.

The client draws a 24-bit color only if the environment variable `COLORTERM` is `truecolor` or `24bit`. Otherwise it draws the closest color of the 256-color table. A name, an index and `default` stay as they are. If your terminal shows 24-bit colors but does not set `COLORTERM`, set it before you start the client:

```sh
COLORTERM=truecolor mu client
```

## The keys table

Each line of `[keys]` binds one key to one entry. An entry is one thing that the client can do, such as `world-next` or `editor-send`. The help of the client lists each entry with what it does, and the page [The client commands](/guides/commands/) lists each entry with its group and its keys. To open the help, press F1 or run `/help-toggle`. A binding replaces the default binding of that key. The value `none` removes the binding, so the key does nothing. Each key that no layer names keeps its default.

### A binding with an argument

A binding can give its entry an argument. Write the entry, one space and the argument, as you type them after the `/` of a command:

```toml
[keys]
"f8" = "world-switch beta/bryn"
"f6" = "pane-tab-send see you"
"leader g 3" = "world-switch 3"
```

F8 then switches to the world `beta/bryn`, as `/world-switch beta/bryn` does. The argument is the whole text after the first space, so it can hold spaces. The client drops the spaces at its two ends. Each entry that takes an argument as a command takes one in a binding. The page [The client commands](/guides/commands/) shows the argument of each entry.

The server does not check the argument when it loads the layer. The entry checks it each time that the key runs. So a binding to a world that does not exist is a good binding, and the key shows the warning of the command, such as `no world is named nowhere`.

A key with `pane-tab-send` and a text sends that text to a game with one press. No default key does that.

A key with modifiers and no binding of its own runs the binding of the same key with no modifiers, with its argument. So with the layer above, Shift+F6 also sends the text. Bind `shift+f6` to `none` to stop that.

By default, Alt+period and Alt+comma step the tabs of the pane that has the scroll keys, as the guide [Layouts](/guides/layouts/#tabs-of-a-group) describes. If you have a second pane with tabs, give it a pair of keys of its own. This layer steps the tabs of the pane `dm` with Alt+N and Alt+P, and no other pane moves:

```toml
[keys]
"alt+n" = "pane-tab-next dm"
"alt+p" = "pane-tab-prev dm"
```

In the editor, Alt+N and Alt+P move the cursor by a paragraph. With this layer they no longer do that. In a world whose layout has no pane `dm`, the two keys show a warning and change nothing.

These values make their layer bad:

- An empty value, or a value that starts with a space.
- A value with a control character, such as a line break.
- An argument for an entry that takes none, such as `world-next 2`.
- No argument for an entry that needs one, such as `world-switch` alone.
- An argument after `none`.

The help shows the argument beside the key, such as `f8 (beta/bryn)`. The row of an entry in the help shows at most 32 columns of keys, and `…` marks a longer text. The detail area below the list shows the keys of the selected entry in full, as far as its two rows hold them.

### The keys of a place

A place is the number of a world in the world tab row, from 1 for the first world. `world-switch` takes a place from 1 to 9 in place of a name, so `/world-switch 2` switches to the second world. By default, the leader, then W, then a digit switches to that place: Ctrl+G, W, 2 for the second world. If the row has no world at that place, the key does nothing.

Earlier versions of the client switched to a place with Alt and a digit. To get those keys back, bind them in `[keys]`:

```toml
[keys]
"alt+1" = "world-switch 1"
"alt+2" = "world-switch 2"
```

### The keys of a modal

A modal is a box that the client draws over its panes, such as the help. While a modal is open, the keys of `[keys]` do not apply. The table `[keys.modal]` applies instead. It binds the keys of the help, the list of commands, the history search, the search view, the list of the drafts and the box `not shown` of arrange mode. It uses the same key names and the value `none`, and it merges key by key, as `[keys]` does.

```toml
# clients/global.toml
[keys.modal]
"q" = "modal-close"
"down" = "none"
```

`[keys.modal]` binds only these entries:

| Entry | What it does |
|---|---|
| `modal-close` | Close the modal, or leave the page of an entry or the argument step |
| `modal-run` | Open the page of the selected entry in the help, run it in the list of commands, put the selected text of the history search in the editor, pull the selected draft into the editor, go to the next older match of the search view, or send the quote of its review step |
| `modal-erase` | Remove the last character of the filter, of the search text, or of the prefix of a quote |
| `modal-up`, `modal-down` | Move the selection by one row |
| `modal-page-up`, `modal-page-down` | Move the selection by one page |
| `modal-top`, `modal-bottom` | Move the selection to the first or the last row |
| `search-kind-next` | In the search view, change the kinds of line |
| `search-older`, `search-newer` | In the search view, go to the next older or the next newer match |
| `search-mark` | In the search view, mark the selected line, or remove its mark. In the review step of a quote, drop the selected row |
| `search-range` | In the search view, start a range at the selected line, or keep the open range |
| `search-quote-preview` | In the search view, show the review step of a quote |
| `draft-next-world` | In the list of the drafts, show the drafts of the next world, or of all worlds |
| `draft-delete` | In the list of the drafts, ask whether to delete the selected draft |
| `help-toggle` | Open or close the help |
| `commands-toggle` | Open or close the list of commands |
| `client-quit` | Leave the client, as in `[keys]` |

The modal entries do not run as commands, and `[keys]` cannot bind them. If a layer removes every key of `modal-close`, no key closes a modal. If `[keys.modal]` binds a plain letter, such as `q` above, you cannot type that letter in the filter or the search text.

One key of `[keys]` still applies in the history search. The key of `history-search` moves the selection up by one row. If `[keys.modal]` binds the same key, that binding wins. But a binding to an entry that acts only in another modal does nothing in the history search. The default `search-range` on Ctrl+R is one, and so are the entries of the list of the drafts. Such a key still moves the selection up. A key that types a character, such as `~`, goes to the search text instead.

In the search view, the key of `search-open` does nothing, unless `[keys.modal]` binds the same key. A key of `search-open` that types a character goes to the search text.

### The keys of the completion menu

The completion menu is the list of matches that Ctrl+Space opens next to the editor. While it is open, the table `[keys.completion]` binds its keys. It uses the same key names, and it merges key by key, as `[keys]` does. It binds only `modal-up`, `modal-down`, `modal-run`, `modal-close`, `modal-erase` and `client-quit`.

```toml
# clients/global.toml
[keys.completion]
"down" = "modal-down"
"up" = "modal-up"
```

A key that `[keys.completion]` does not bind closes the menu and then acts as it does with no menu. A printable character is different: it goes to the editor, and the menu stays open. A key bound to `none` does nothing, and the menu stays open. A key that `[keys]` binds to `editor-send` or `editor-send-lines` only closes the menu, so no key in the menu sends a line.

### The keys of arrange mode

Arrange mode is the mode that Alt+L starts, to move the blocks of the screen. The guide [The layout of the client](/guides/layouts/) describes it. While the mode is on, the keys of `[keys]` do not apply. The table `[keys.arrange]` binds the keys of the mode instead. It uses the same key names and the value `none`, and it merges key by key, as `[keys]` does. It binds only the arrange entries, `editor-undo` and `client-quit`.

```toml
# clients/global.toml
[keys.arrange]
"s" = "arrange-save"
"q" = "arrange-cancel"
```

These are the arrange entries:

| Entry | Result |
|---|---|
| `arrange-save` | Saves the layout and leaves the mode |
| `arrange-cancel` | Drops the pick. With no pick, it restores the layout and leaves the mode |
| `arrange-pick-1` to `arrange-pick-26` | Picks the block of that slot, or names it as the second block |
| `arrange-above`, `arrange-below`, `arrange-left`, `arrange-right` | Places the pick on that side of its neighbor. With a second block, places the pick on that side of the second block |
| `arrange-stack` | Puts the pick in the pane of the second block, as a stack |
| `arrange-grow`, `arrange-shrink` | Makes the pick larger or smaller by one step |
| `arrange-hide` | Hides the pick |
| `arrange-add` | Lists the blocks that the layout can take. A pick key of the list picks one |
| `arrange-rename` | Gives the pick another name |
| `arrange-show` | Sets the streams that the picked output shows |
| `arrange-omit` | Sets the streams that the picked output leaves out |
| `arrange-list-unshown` | Lists the streams that no pane shows |
| `arrange-save-as` | Saves the layout under another name |

By default, Ctrl+S runs `arrange-save` and Esc runs `arrange-cancel`. Enter does nothing, and the last row then names the save key. The keys `,`, `.` (key name `period`), `;`, `'` and `w` run `arrange-rename`, `arrange-show`, `arrange-omit`, `arrange-list-unshown` and `arrange-save-as`. The letters `h`, `j`, `k` and `l` run `arrange-left`, `arrange-below`, `arrange-above` and `arrange-right`. The arrow keys are the second key of the same four entries. The other letters but `w`, in the order of the alphabet, run `arrange-pick-1` to `arrange-pick-21`. So `g` picks the block of slot 7, and `i` picks the block of slot 8. The entries `arrange-pick-22` to `arrange-pick-26` have no default key, and a layout holds fewer blocks than that. A binding of `[keys.arrange]` still replaces the default of its key, so a table that you saved before keeps its meaning.

The slots of the pick entries follow the blocks in the order of the screen. Each block shows the first key of its pick entry as its mark, in uppercase, such as `A` or `F2`. A block whose pick entry has no key shows no mark, but a drag can still move it. The last row of the mode names the keys of the arrange keymap. In the mode, `editor-undo` takes back the last change of the mode, and not the text of the editor.

A key with modifiers and no binding runs the binding of the same key with no modifiers, so Ctrl+A picks as `a` does. Bind the key to `none` to stop that. The arrange entries do not run as commands, and `[keys]` cannot bind them. If you bind a letter to another entry, that letter no longer picks its block. Its block then shows the next key of its pick entry, or no mark.

Three entries leave the mode: `arrange-save`, `arrange-cancel` and `client-quit`. `arrange-save-as` also ends the mode when you accept its name, but this check does not count it. After the layers merge, one key or one step of the mouse wheel must run one of them. If none does, no key ends the mode. So the server does not use the table `[keys.arrange]` of any layer, and arrange mode has its default keys. A warning notice in the client names `keys.arrange` and the three entries, and `mu config show` prints the same notice and the default keys. The layer stays good, so its other tables apply. The server makes this test again for each new configuration. So when you correct the table, the warning does not come again, and your bindings apply.

### The keys of the confirm box

The confirm box asks before you [leave the client](#leave-the-client). While it is open, only the table `[keys.confirm]` applies. It uses the same key names and the value `none`, and it merges key by key, as `[keys]` does. It binds only two entries: `modal-run` ends the client, and `modal-close` closes the box.

```toml
# clients/global.toml
[keys.confirm]
"y" = "modal-run"
"n" = "modal-close"
"space" = "none"
```

The box names the first keys of each answer, so with this table it shows `enter or y leaves, esc stays`. The same keys answer on a small screen and during the loading of the journal.

If you bind a key of `client-quit` to `modal-run`, that key also confirms. With `"ctrl+c" = "modal-run"`, two presses of Ctrl+C end the client, and so does a Ctrl+C that you hold down.

A key with modifiers does not run the binding of the same key with no modifiers, so Shift+Enter does nothing. The table takes no key sequence and no step of the mouse wheel.

After the layers merge, one key must run `modal-run`, and one key must run `modal-close`. If not, the server does not use the table `[keys.confirm]` of any layer, and the box has its default keys. A warning notice names `keys.confirm` and the two entries. The layer stays good, as with `[keys.arrange]`.

### Default keys

These are the keys of the client before any layer changes them. A row that starts with `leader` is a key sequence after Ctrl+G, as the part [Key sequences](#key-sequences) describes. Up on the first line of the editor and Down on its last line walk the history. Ctrl+P does what Up does, and Ctrl+N does what Down does. Each one moves the cursor one line, and on the first or the last line it walks the history. Alt+Right and Alt+Down switch to the next world, and Alt+Left and Alt+Up switch to the world before. Earlier versions of the client switched worlds with Ctrl+N and Ctrl+P. To get those keys back, bind them in `[keys]`:

```toml
[keys]
"ctrl+n" = "world-next"
"ctrl+p" = "world-prev"
```

A table also lists each step of the mouse wheel that its context binds, as `wheel-up` and `wheel-down`. In the panes, each step scrolls the pane under the pointer three rows. The part [The scroll of a pane](#the-scroll-of-a-pane) tells which pane the keys scroll.

The keys of the panes, which `[keys]` changes:

<!-- default keys: keys -->

| Key | Entry |
|---|---|
| `ctrl+c` | `client-quit` |
| `ctrl+d` | `client-quit` |
| `f1` | `help-toggle` |
| `ctrl+shift+p` | `commands-toggle` |
| `esc` | `alert-dismiss` |
| `alt+e` | `editor-next` |
| `alt+l` | `arrange-start` |
| `enter` | `editor-send` |
| `ctrl+m` | `editor-send` |
| `alt+enter` | `editor-send-lines` |
| `ctrl+enter` | `editor-send-lines` |
| `shift+enter` | `editor-newline` |
| `ctrl+j` | `editor-newline` |
| `alt+r` | `editor-join-lines` |
| `ctrl+u` | `editor-delete-to-start` |
| `ctrl+z` | `editor-undo` |
| `ctrl+shift+z` | `editor-redo` |
| `tab` | `completion-accept` |
| `shift+tab` | `completion-next` |
| `ctrl+space` | `completion-menu` |
| `up` | `history-prev` |
| `down` | `history-next` |
| `ctrl+p` | `history-prev` |
| `ctrl+n` | `history-next` |
| `ctrl+r` | `history-search` |
| `ctrl+f` | `search-open` |
| `pageup` | `scroll-page-up` |
| `pagedown` | `scroll-page-down` |
| `alt+right` | `world-next` |
| `alt+down` | `world-next` |
| `alt+left` | `world-prev` |
| `alt+up` | `world-prev` |
| `alt+home` | `scroll-top` |
| `alt+end` | `scroll-bottom` |
| `alt+s` | `scroll-next` |
| `alt+period` | `pane-tab-next` |
| `alt+,` | `pane-tab-prev` |
| `wheel-up` | `scroll-up` |
| `wheel-down` | `scroll-down` |
| `ctrl+g` | `leader-start` |
| `leader w n` | `world-next` |
| `leader w p` | `world-prev` |
| `leader w c` | `world-connect` |
| `leader w d` | `world-disconnect` |
| `leader w 1` | `world-switch 1` |
| `leader w 2` | `world-switch 2` |
| `leader w 3` | `world-switch 3` |
| `leader w 4` | `world-switch 4` |
| `leader w 5` | `world-switch 5` |
| `leader w 6` | `world-switch 6` |
| `leader w 7` | `world-switch 7` |
| `leader w 8` | `world-switch 8` |
| `leader w 9` | `world-switch 9` |
| `leader e n` | `editor-next` |
| `leader e s` | `editor-send-stop` |
| `leader p n` | `pane-next` |
| `leader t n` | `pane-tab-next` |
| `leader t p` | `pane-tab-prev` |
| `leader l n` | `layout-next` |
| `leader l l` | `layout-list` |
| `leader l p` | `plan-show` |
| `leader l a` | `arrange-start` |
| `leader s n` | `scroll-next` |
| `leader s t` | `scroll-top` |
| `leader s b` | `scroll-bottom` |
| `leader s q` | `search-quote-open` |
| `leader h` | `help-toggle` |
| `leader c` | `commands-toggle` |

<!-- end of default keys -->

The keys of a modal, which `[keys.modal]` changes:

<!-- default keys: keys.modal -->

| Key | Entry |
|---|---|
| `esc` | `modal-close` |
| `f1` | `help-toggle` |
| `up` | `modal-up` |
| `down` | `modal-down` |
| `pageup` | `modal-page-up` |
| `pagedown` | `modal-page-down` |
| `home` | `modal-top` |
| `end` | `modal-bottom` |
| `enter` | `modal-run` |
| `backspace` | `modal-erase` |
| `ctrl+c` | `client-quit` |
| `ctrl+d` | `client-quit` |
| `ctrl+shift+p` | `commands-toggle` |
| `tab` | `search-kind-next` |
| `ctrl+p` | `search-older` |
| `ctrl+n` | `search-newer` |
| `ctrl+t` | `search-mark` |
| `ctrl+r` | `search-range` |
| `alt+enter` | `search-quote-preview` |
| `ctrl+enter` | `search-quote-preview` |
| `ctrl+w` | `draft-next-world` |
| `ctrl+x` | `draft-delete` |
| `wheel-up` | `modal-up` |
| `wheel-down` | `modal-down` |

<!-- end of default keys -->

The keys of the completion menu, which `[keys.completion]` changes:

<!-- default keys: keys.completion -->

| Key | Entry |
|---|---|
| `tab` | `modal-down` |
| `shift+tab` | `modal-up` |
| `enter` | `modal-run` |
| `esc` | `modal-close` |
| `ctrl+space` | `modal-close` |
| `backspace` | `modal-erase` |
| `ctrl+c` | `client-quit` |
| `ctrl+d` | `client-quit` |
| `wheel-up` | `modal-up` |
| `wheel-down` | `modal-down` |

<!-- end of default keys -->

The keys of arrange mode, which `[keys.arrange]` changes. No step of the mouse wheel has a binding:

<!-- default keys: keys.arrange -->

| Key | Entry |
|---|---|
| `ctrl+s` | `arrange-save` |
| `esc` | `arrange-cancel` |
| `h` | `arrange-left` |
| `j` | `arrange-below` |
| `k` | `arrange-above` |
| `l` | `arrange-right` |
| `left` | `arrange-left` |
| `down` | `arrange-below` |
| `up` | `arrange-above` |
| `right` | `arrange-right` |
| `=` | `arrange-stack` |
| `>` | `arrange-grow` |
| `<` | `arrange-shrink` |
| `-` | `arrange-hide` |
| `plus` | `arrange-add` |
| `,` | `arrange-rename` |
| `period` | `arrange-show` |
| `;` | `arrange-omit` |
| `'` | `arrange-list-unshown` |
| `w` | `arrange-save-as` |
| `a` | `arrange-pick-1` |
| `b` | `arrange-pick-2` |
| `c` | `arrange-pick-3` |
| `d` | `arrange-pick-4` |
| `e` | `arrange-pick-5` |
| `f` | `arrange-pick-6` |
| `g` | `arrange-pick-7` |
| `i` | `arrange-pick-8` |
| `m` | `arrange-pick-9` |
| `n` | `arrange-pick-10` |
| `o` | `arrange-pick-11` |
| `p` | `arrange-pick-12` |
| `q` | `arrange-pick-13` |
| `r` | `arrange-pick-14` |
| `s` | `arrange-pick-15` |
| `t` | `arrange-pick-16` |
| `u` | `arrange-pick-17` |
| `v` | `arrange-pick-18` |
| `x` | `arrange-pick-19` |
| `y` | `arrange-pick-20` |
| `z` | `arrange-pick-21` |
| `ctrl+z` | `editor-undo` |
| `ctrl+c` | `client-quit` |
| `ctrl+d` | `client-quit` |

<!-- end of default keys -->

The keys of the confirm box, which `[keys.confirm]` changes:

<!-- default keys: keys.confirm -->

| Key | Entry |
|---|---|
| `enter` | `modal-run` |
| `space` | `modal-run` |
| `esc` | `modal-close` |

<!-- end of default keys -->

### Key names

A key name is zero or more modifiers, then one key, joined with `+`. The modifiers are `ctrl`, `alt`, `shift` and `super`. Their order does not matter. Each modifier can occur once.

The key is one of these:

- One character, such as `n` or `1`. A letter is lowercase. To name a capital letter, use `shift` and the lowercase letter, such as `shift+n`.
- `plus` for the `+` key, and `space` for the space bar. The names `.` and `period` are the same key.
- `wheel-up` and `wheel-down` for a step of the mouse wheel. A wheel name takes no modifier, so `ctrl+wheel-up` is a bad key name. A step with a modifier held runs the binding of the step. The value `none` makes a step do nothing.
- The name of a special key. These are the special keys:

  | Group | Names |
  |---|---|
  | Edit | `enter`, `tab`, `backspace`, `esc`, `insert`, `delete` |
  | Move | `up`, `down`, `left`, `right`, `home`, `end`, `pageup`, `pagedown` |
  | Function | `f1` to `f12` |

`shift` goes only with a letter or a special key. The terminal sends Shift and another character as a different character, such as `!` for Shift+1. To bind that key, bind `!` itself.

A control character, such as a tab or a carriage return, is not a key name. Use the name of the key, such as `tab` or `enter`.

### Key sequences

A key sequence is two to four keys that you press one after the other. In `[keys]`, write the key names of the sequence with one space between them, such as `"ctrl+o w" = "world-next"`. The first key of a sequence can also be the word `leader`. The word stands for each key that runs the entry `leader-start`. By default, Ctrl+G runs `leader-start`. So `"leader l n" = "layout-next"` means Ctrl+G, then L, then N.

```toml
# clients/global.toml
[keys]
"ctrl+o" = "leader-start"
"ctrl+g" = "none"
"leader x" = "plan-show"
```

This layer moves the leader to Ctrl+O, and binds `leader x` to `plan-show`. The default sequences then start with Ctrl+O. The entry `leader-start` can also run from the list of commands, or as the command `/leader-start`.

After the first key of a sequence, the client waits for the next key. The wait has no time limit. While a sequence waits, the statusline shows the keys so far and each next key. A next key that ends a sequence shows the entry that it runs. A next key that goes on shows the group of the entries after it, or `more` for entries of more than one group:

```text
leader: w Worlds  e Editor  p Blocks  l more  s more  h help-toggle  c commands-toggle
```

A key that is not a next key ends the wait. The client then drops that key, so it does nothing else. Esc, Ctrl+C and Ctrl+D also end the wait and do nothing else. So to quit during a wait, press Ctrl+C two times, and then Enter. A press of a mouse button, a step of the mouse wheel and a paste also end the wait. Then they act as they do with no wait. A move of the mouse and output from a world do not end the wait. A later key of a sequence can have a modifier held, such as Shift+F. If no sequence names it, it runs as the same key with no modifier.

The help lists each sequence of an entry after its single keys, such as `alt+right, alt+down, ctrl+g w n`. The help shows the word `leader` as the key that runs `leader-start`.

Only `[keys]` takes a key sequence. These key sequences make their layer bad:

- The word `leader` alone, or after the first key.
- `esc` after the first key. Esc always ends a wait.
- A wheel name in a sequence.
- More than four keys, a space at an end, or two spaces in a row. To name the space bar, write `space`.
- A sequence bound to `leader-start`.
- A sequence in `[keys.modal]`, `[keys.completion]`, `[keys.arrange]` or `[keys.confirm]`.

A key cannot both run an entry and start a sequence. If one layer binds a key and also a sequence whose first keys are that key, the layer is bad, such as `ctrl+o` and `ctrl+o w`. If a later layer binds such a key, only the binding of the later layer applies. The defaults count as the earliest layer. For example, a layer with `"ctrl+g x" = "world-next"` removes the default leader on Ctrl+G. The word `leader` clashes only with the word `leader`.

`"none"` on a key sequence removes the sequence. The help and the statusline then no longer list it.

:::caution
If you bind a printable key in `[keys]`, the key no longer types its character in the editor. This holds for a key alone and for the first key of a sequence. Start a sequence with a key that has a modifier, or with `leader`.
:::

### Kept keys

The key Alt+E runs `editor-next`, which gives the input focus to the next editor of the layout. The entries `pane-next` and `layout-next` have no default single key. The sequences `leader p n` and `leader l n` run them. The guide [The layout of the client](/guides/layouts/) describes them.

### Keys that a terminal does not send

Some terminals do not send each key. In Terminal.app on macOS, the Option key types a character unless the setting "Use Option as Meta key" is on. So Alt+Home, Alt+End and each other key with Alt do not reach the client. Terminal.app also sends Ctrl+Shift+Z as Ctrl+Z, so the key runs undo and not redo. In such a terminal, bind those entries to other keys in `[keys]`.

Terminal.app and Ghostty on macOS send Option+Left and Option+Right as the word moves Esc B and Esc F by default. So these keys move the cursor by one word in the editor, and do not switch the world. In such a terminal, Alt+Up and Alt+Down, and the sequences `leader w n` and `leader w p`, still switch the world. The client reads Alt and an arrow only from the code `CSI 1;3` and the letter of the arrow, which most terminals send. A terminal that sends Esc and then the code of the arrow gives the client Esc and some typed text.

A terminal without the kitty keyboard protocol sends Ctrl+Shift+P as Ctrl+P, so the key runs `history-prev` and does not open the list of commands. In such a terminal, run `/commands-toggle`, or bind `commands-toggle` to another key in `[keys]` and `[keys.modal]`.

## A bad layer

A bad layer does not stop the server or the client. The server skips the whole layer and uses the good layers. A skipped layer counts as a file that does not exist. No field and no binding of a bad layer applies. The server writes one line to stderr that names the file and the reason. Each client that the layer applies to shows a notice with the same text. The client shows the notice once, until you fix the layer.

These layers are bad:

- A file that the server cannot read.
- A file that is not TOML. The notice names the file and the line.
- An unknown field or table, such as `[server]`, or a value of the wrong type. The notice names the file and the field.
- An `echo` value that is not `show`, `dim` or `hide`.
- A layer with a bad binding. The notice names the file and the binding. These bindings are bad: a bad key name, an unknown entry, and a value that the part [A binding with an argument](#a-binding-with-an-argument) lists. A modal entry in `[keys]` is bad, and so is an entry other than a modal entry, `help-toggle`, `commands-toggle` and `client-quit` in `[keys.modal]`. An entry other than `modal-up`, `modal-down`, `modal-run`, `modal-close`, `modal-erase` and `client-quit` in `[keys.completion]` is bad. An arrange entry in `[keys]`, `[keys.modal]` or `[keys.completion]` is bad, and so is an entry other than an arrange entry, `editor-undo` and `client-quit` in `[keys.arrange]`. An entry other than `modal-run` and `modal-close` in `[keys.confirm]` is bad, and so is a step of the mouse wheel there. A table in `[keys]` other than `modal`, `completion`, `arrange` and `confirm`, such as `[keys.editor]`, is also bad. Two names of the same key in one layer are also bad, such as `ctrl+shift+z` and `shift+ctrl+z`. The part [Key sequences](#key-sequences) lists the bad key sequences.
- A file under `clients/` that is not one of the layer files, such as `clients/extra.toml` or `clients/os/windows.toml`.
- A file in `clients/devices/` whose name is not the id of a device, such as `clients/devices/laptop.toml`. The guide [Devices on other machines](/guides/devices/#move-an-old-settings-file) tells how to move an old file.
- A file in `clients/surfaces/` whose path is not the id of a device and the id of one of its surfaces.

A layer that binds a key to an old name of an entry, such as `focus-next` or `quit`, is bad too. The notice of such a layer ends with `old form, step command-names: run mu migrate --apply`. A layer with the value `tab-next`, `tab-send` or `world-switch-1` to `world-switch-9` is bad in the same way, and its notice names the step `key-arguments`. Run `mu migrate --apply` once, and each step writes the new values into the layer. It keeps each key and each comment. The page [Command names](/decisions/command-names/) lists the old names with their new names.

## See the configuration of a client

To see the configuration that a client on this machine gets, run:

```bash
mu config show
```

This is the configuration of the device, with no settings of a [surface](#the-surfaces-of-a-device). To see the one of a surface, add its name, such as `--surface chat`. To see the one of another device, add `--device laptop`, or `--surface laptop#chat` for a surface of that device. You cannot give both flags.

The first line is `# revision <text>`. A change to a layer of that client gives a new revision. The output is TOML. A comment after each field and each binding names the layer that set it, or `default`. The output also lists each default key that no layer replaces. The notices of the bad layers of that client go to stderr.

`mu config show` takes the flag `--server` with the same rules as `mu client`. If no device has the name of `--device`, it shows the configuration with no settings of a device, and stderr says so. If no surface has the name of `--surface`, it shows nothing and exits with status 1. The verb also takes `--kind`, with the default `tui`, and `--os`, with the default of the machine. It never starts a server. If no server answers, it exits with status 1, and the error names the URL.

To see one field and not all of them, use `mu device get` or `mu surface get`. The guide [Devices on other machines](/guides/devices/#change-one-setting) describes them.

## Reload the configuration

To make the server read its configuration directory again, run:

```bash
mu config reload
```

`mu config reload` takes the flag `--server` with the same rules as `mu client`. It never starts a server. The server applies the new client layers, and each attached client gets its new keys, echo line, layout, tab label, statusline and rules for a seen line.

The server also applies the worlds, and each attached client follows its list. A new world gets a tab. A removed world loses its tab, and the next world becomes the current world. A notice names the world that left and the new current world. The client keeps the lines, the editor text and the history of that world, and shows them if the world comes back. The page [Configuration](/guides/configuration/) tells what a reload does with each world, and the lines that the command prints.

The server does not apply a change to `server.toml`. If that file changed after the start of the server, the command prints one line on stdout: `server.toml: the change applies at the restart of the server`. To apply the change, run `mu server restart`. The guide [The server process](/guides/server/) tells what a restart keeps.

The command writes one line to stderr for each bad file. If a file is bad, the exit status is 1. Otherwise it is 0. The good layers and the good worlds apply in both cases.
