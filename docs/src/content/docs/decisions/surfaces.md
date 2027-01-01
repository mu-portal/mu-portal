---
title: Surfaces
description: A surface is one window or one running terminal client. Its layout and its world tabs say what it shows, and it has no mode.
sidebar:
  order: 43
---

## Decision

A person uses mu on more than one screen: two terminals on one machine, a window of a Mac app, a phone. Each of them is a surface. This page says what a surface is, what it shows and what it keeps. The page records the decision. The part [What is built](#what-is-built) says how much of it exists. The page [The client commands](/guides/commands/) lists the commands that exist, and the page [Target architecture](/architecture/target/) shows the state of each client.

### The model

Each term builds on the terms before it.

1. A world is one character on one game.
2. A line is one line of text. It comes from a world, or mu writes it.
3. A stream is a named set of lines. The line rules of the server put each line of a game in one or more streams.
4. A block is one part of the screen: `tabs`, `output`, `editor` or `statusline`.
5. A pane is a rectangle of the screen. It holds one block, or a stack of blocks that shows one of them at a time.
6. A layout is a plan that places the blocks, with its quiet streams, the tables of its outputs and the tables of its bound editors.
7. An output shows lines, and it is a filter with two parts. `show` and `omit` choose the streams, and `worlds` chooses the worlds. An output with no `worlds` shows the current world.
8. A surface is one window of an app, or one running terminal client. It uses one layout at a time.
9. The world tabs of a surface are the worlds that the surface lists. The block `tabs` shows them, and a layout with no block `tabs` has them too.
10. The current world of a surface is the world of its selected world tab.
11. A device is a machine, or an account on a machine. A surface runs on one device.

So a pane shows the lines of one or more streams, from one or more worlds. Only its output decides that.

### A surface has no mode

- A surface belongs to no world. Its outputs choose the worlds that it shows.
- No surface is tied to one world. No surface follows another surface or a device.
- Two surfaces whose layouts name the same streams and the same worlds show the same lines. Nothing links the two.
- The current world is no mode. It is the world that each output with no `worlds` shows, and the target of each editor that names no other target. A command that takes a world and names none acts on it. The table `[world-layouts]` can choose the layout by it, so the layout of a surface can change with its current world.

### What a surface keeps

A surface keeps the layout that it uses, its world tabs and their order, its current world and its focus. The server stores them. The scroll position and the selection stay in the client that draws the surface.

The settings of a surface are a client layer, as the settings of a device are. They come last, so a surface shows the layout of its device until the person chooses another one for it.

These things belong to the device or to the person, and not to the surface:

- The unsent text of the editors. The [drafts](/guides/client/#the-drafts) are in a file on the device. A client that ends leaves its drafts to the next client on that device, whatever surface that client runs.
- The settings of the device. They apply to each surface that has no value of its own.
- The history of the typed texts and the lines. They belong to the worlds.

A surface does not keep what the person saw. A line that the person saw on one surface counts as seen on each other surface. The decision [Presence](/decisions/presence/) gives that rule.

### The identity of a surface

- A surface gets an id from the server. The id never changes.
- Stored data and the API hold the id of the device and the id of the surface together, because a device can use only its own surfaces.
- Each surface that is built today has a name. A person gives the name and can change it, and the id stays. Two surfaces of one device cannot have the same name.
- A terminal client with no name in its command runs the surface `default`. That surface is like each other one, so the lists show it, and a person can rename it or remove it.
- A surface with a name lasts until the person removes it, or until the owner revokes its device.
- One client runs a surface at a time. A second client that asks for the same surface gets an error that says so. The surface is free when the connection of its client ends. The server keeps in no file that a surface is in use, so a killed client or a killed server leaves no surface that nobody can use.
- A device with the scope `read` can change nothing on the server, so its clients run no surface. They run with the settings of the device.
- A device gets an id from the server. It never changes, and the name of the device can change. The part [The id of a device](/decisions/ids-and-names/#the-id-of-a-device) gives the rules.
- The host of the server is one device. Two terminals on the host are two surfaces of that device.

The page [Ids and names](/decisions/ids-and-names/#the-id-of-a-surface) gives the rules of the id.

### The world tabs of a surface

The defined worlds are all worlds that the configuration of the server holds. A surface need not list each of them.

- A person can keep a world in the world tabs of a surface, and can drop it again. The commands are `world-tab-keep` and `world-tab-drop`. A kept world has a world tab, connected or not.
- Each defined world starts as kept. So a surface shows a world tab for each defined world until the person drops one.
- A defined world that the person dropped has a world tab while it is connected.
- `world-next` and `world-prev` step only through the world tabs of the surface. They do so also when the layout hides the block `tabs`.
- The world tabs have two orders, and the configuration chooses one: a fixed order that the person sets, and an order by state.
- The block `tabs` shows the world tabs as a row or as a column. The column is a block of the layout and not a fixed part of a window, so each client draws it from the same layout.
- A client layer holds the choice of the world tabs. The server stores it, as it stores each other part of the configuration.

### The target of an editor

A layout can hold several editors, and each editor has a target. An editor shows where the layout places it, also while another block has the focus. So the person sees each editor and can go to it.

- The default target is the current world. The text goes there as the person typed it.
- The target can also be an output with the group `player`, such as an output of the pages. A layout binds the editor to it. The text then goes to the persons of the pane tab in front of that output, in the world of that pane tab. mu writes the command of the game around the text, as the entry `pane-tab-send` does.

An editor that is bound to such an output is a little different from the others:

- The line below it names the persons that the next text goes to.
- On the pane tab `all`, no persons are the target, and `name=text` starts a new page.
- A client command and a page command of the game go as the person typed them.
- Each conversation has its own unsent text and its own history.

Each text goes to one world, whatever the target is.

### The unseen activity

The unseen activity is the lines that the person did not see yet. mu knows it for each world and each stream from the read positions, and they belong to the person, not to one surface. So a world tab can show it for each stream. A surface shows a mark by its own layout, and a visit to a world clears the mark on that surface alone, as the decision [Presence](/decisions/presence/) says.

Whether it is the turn of the person in a scene is another fact, and mu does not find it. To find it, mu must know the speaker of each pose. A pose is free text, and no rule gives its speaker on each game. So mu does not guess the speaker of a line. It knows the persons of a line from a game only where a pattern of the configuration finds them, as the [page patterns](/guides/configuration/#the-names-of-players) do for a page.

### What is built

The terminal client runs a surface, and `mu surface` lists, shows, renames, edits and removes them. The guide [The client configuration](/guides/client/#the-surfaces-of-a-device) shows how to use them. The server stores the id, the name, the settings, the time of the last use and the current world of each surface.

These parts are not built yet:

- The choice of the world tabs and their orders. Each surface has a world tab for each world that the server lists.
- The focus of a surface. The server does not store it.
- The target of an editor that is not the current world.
- A surface with no name, such as a second window of an app. It goes when the person closes it. It comes with the app for the Mac.
- The apps for the Mac, the iPad and the iPhone.

## Reason

- One mechanism decides what a pane shows: the filter of its output. A layout already says which streams and which worlds each output shows. A mode of the surface gives a second answer to the same question, and the two can disagree.
- An output can show a set of worlds, so a surface can show several worlds at one time. A surface that belongs to one world cannot say that.
- A surface that follows another one changes only its current world. A layout whose outputs name their worlds needs no current world from another surface, and both surfaces get the same lines with no link.
- The current world stays, because a text must go to one world, and because most layouts show one world at a time and change it through the world tabs.
- A person with many worlds does not want a world tab for each of them on each surface. A phone can list two worlds while the Mac lists them all.
- A name can change, and an id cannot. Stored data that points to an id needs no edit after a rename.
- Two clients on one surface can disagree about its current world, and each start then shows the world of the one that changed it last. With one client at a time, a surface always comes back as the person left it.
- A hidden surface for a client with no name is a thing that the person cannot see, rename or remove. With the name `default`, one rule holds for all surfaces.

## Alternatives

- A mode for each surface: free, tied to one world, or following another surface. It needs a rule for each pair of modes and a field for each surface. A layout already gives the same result.
- A client that follows the current world of another device. The presence record holds the value that it needs. It adds nothing, for the same reason: an output that names its worlds shows the same lines on both surfaces.
- No current world. Each output then always names its worlds, the main output groups its lines by world, and each editor links to one output. This form is more general, and it lets one screen show two worlds side by side with an editor each. It replaces the central rule of the client core, and most layouts never show two worlds at one time. The rare layout that does can still use an output with `worlds`.
- A world tab for each defined world, with no choice. It is where each surface starts, and it is right for a person with a few worlds. With many worlds, the row holds worlds that the person does not use on that surface, so the person can drop them.
- The name of a surface as its identity. A rename then changes the key of each stored layout and of the presence record.
- More than one client on one surface. Each change of the layout or of the current world then needs a rule for the other client.

## Consequences

- The words "pinned" and "following" do not describe a surface, and no page calls a client a "companion" of another one. The word for a world that stays in the world tabs is "kept".
- The iPad app is no special kind of client. It is a surface, and a layout with no `main` makes it a screen for the side streams.
- No entry uses the bare noun `tab`. An entry for a pane tab has a name that starts with `pane-tab-`, as `pane-tab-next` and `pane-tab-send` do. An entry for a world tab has a name that starts with `world-tab-`.
- Stored data that points to a surface or to a device holds its id and not its name. For a surface, that is the id of its device and the id of the surface together. That is a change of stored data, so it ships a migration, as the page [Stored data and safety](/contributing/stored-data/) asks.
- The settings of a surface are the file `clients/surfaces/<device id>/<surface id>.toml`, after the layer of the device. The decision [Configuration ownership](/decisions/configuration-ownership/#the-layer-order) holds the order of the layers.
- A second `mu client` on one machine needs the flag `--surface`, because the first one runs the surface `default`.
