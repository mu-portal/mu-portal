---
title: Surfaces
description: A surface is one window or one running terminal client. Its layout and its world tabs say what it shows, and it has no mode.
sidebar:
  order: 43
---

## Decision

A person uses mu on more than one screen: two terminals on one machine, a window of the planned Mac app, a phone. Each of them is a surface. This page says what a surface is, what it shows and what it keeps. Some parts are built and some are planned, and the last part of this section says which.

### The model

Each term builds on the terms before it.

1. A world is one character on one game.
2. A line is one line of text. It comes from a world, or mu writes it.
3. A stream is a named set of lines. The line rules of the server put each line of a game in one or more streams.
4. A block is one part of the screen: `tabs`, `output`, `editor` or `statusline`.
5. A pane is a rectangle of the screen. It holds one block, or a stack of blocks that shows one of them at a time.
6. A layout is a plan that places the blocks, with the tables of its outputs.
7. An output shows lines, and it is a filter with two parts. `show` and `omit` choose the streams, and `worlds` chooses the worlds. An output with no `worlds` shows the current world.
8. A surface is one window of an app, or one running terminal client. It uses one layout.
9. The world tabs of a surface are the worlds that its block `tabs` lists.
10. The current world of a surface is the world of its selected world tab.
11. A device is a machine, or an account on a machine. A surface runs on one device.

So a pane shows the lines of one or more streams, from one or more worlds. Only its output decides that.

### A surface has no mode

- A surface belongs to no world. Its outputs choose the worlds that it shows.
- No surface is tied to one world. No surface follows another surface or a device.
- Two surfaces whose layouts name the same streams and the same worlds show the same lines. Nothing links the two.
- The current world has two uses only. Each editor of the surface sends its text there, and each output with no `worlds` shows it.

### What a surface keeps

A surface keeps the layout that it uses, its world tabs and their order, its current world and its focus. The scroll position, the selection and the typed text stay in the client that draws the surface.

A surface does not keep what the person saw. A line that the person saw on one surface counts as seen on each other surface. The decision [Presence](/decisions/presence/) gives that rule.

### The identity of a surface

- A surface gets an id from the system. The id never changes.
- A surface can have a name. A person gives the name and can change it, and the id stays.
- A surface with a name lasts. A surface with no name goes when the person closes it.
- A device gets an id from the system by the same rule.

### The world tabs of a surface

The defined worlds are all worlds that the configuration of the server holds. A surface need not list each of them.

- A person can keep a world in the world tabs of a surface, and can drop it again. The commands are `world-tab-keep` and `world-tab-drop`. A kept world has a world tab, connected or not.
- A defined world that is not kept has a world tab while it is connected.
- `world-next` and `world-prev` step only through the world tabs of the surface. They do so also when the layout hides the block `tabs`.
- The world tabs have two orders, and the configuration chooses one: a fixed order that the person sets, and an order by state.
- The block `tabs` shows the world tabs as a row or as a column. The column is a block of the layout and not a fixed part of a window, so each client draws it from the same layout.
- A client layer holds the choice of the world tabs. The server stores it, as it stores each other part of the configuration.

### The target of an editor

A layout can hold several editors, and each editor has a target.

- The default target is the current world. The text goes there as the person typed it.
- The target can also be an output with a group, such as an output of the pages. The text then goes to the persons of the pane tab in front of that output, in the world of that pane tab. mu writes the command of the game around the text, as the entry `tab-send` does.

Each text goes to one world, whatever the target is.

### The unseen activity

The unseen activity is the lines that the person did not see yet. mu knows it for each world and each stream, and it belongs to the person, not to one surface. So a world tab can show it for each stream, and each surface shows the same values.

Whether it is the turn of the person in a scene is another fact. It stays true after the person saw each line, and mu must know the speaker of each pose to find it. It is not part of this decision.

### Built and planned

| Part | State |
|---|---|
| The world, the line, the stream, the block, the pane, the layout, and the output with `show`, `omit` and `worlds` | Built |
| One current world and one layout for each running terminal client | Built |
| The read positions for each world and stream, shared by each device of the person | Built |
| The entry `tab-send`, which sends to the persons of a pane tab | Built |
| The id and the name of a surface, and the id of a device | Planned |
| Two surfaces on one device with a layout each. Today the second one needs a device name of its own, as the guide [Layouts](/guides/layouts/#a-second-screen) shows | Planned |
| The commands `world-tab-keep` and `world-tab-drop`, and the two orders of the world tabs | Planned |
| The block `tabs` as a column | Planned |
| An editor with an output as its target | Planned |
| The unseen activity of each stream on a world tab | Planned |
| The Mac app and the apps for the iPad and the iPhone, as the page [Target architecture](/architecture/target/) shows them | Planned |

## Reason

- One mechanism decides what a pane shows: the filter of its output. A layout already says which streams and which worlds each output shows. A mode of the surface gives a second answer to the same question, and the two can disagree.
- An output can show a set of worlds, so a surface can show several worlds at one time. A surface that belongs to one world cannot say that.
- A surface that follows another one changes only its current world. A layout whose outputs name their worlds needs no current world from another surface, and both surfaces get the same lines with no link.
- The current world stays, because a text must go to one world, and because most layouts show one world at a time and change it through the world tabs.
- A person with many worlds does not want a world tab for each of them on each surface. A phone can list two worlds while the Mac lists them all.
- A name can change, and an id from the system cannot. Stored data that points to an id needs no edit after a rename.

## Alternatives

- A mode for each surface: free, tied to one world, or following another surface. It needs a rule for each pair of modes and a field for each surface. A layout gives the same result with what it has today.
- A client that follows the current world of another device. The presence record holds the value that it needs. It was dropped for the same reason: an output that names its worlds shows the same lines on both surfaces.
- No current world. Each output then always names its worlds, the main output groups its lines by world, and each editor links to one output. This form is more general, and it lets one screen show two worlds side by side with an editor each. It replaces the central rule of the client core, and most layouts never show two worlds at one time. The rare layout that does can still use an output with `worlds`.
- A world tab for each defined world, as today, with no choice. It is the default, and it stays right for a person with a few worlds.
- The name of a surface as its identity. A rename then changes the key of each stored layout and of the presence record.

## Consequences

- The words "pinned" and "following" do not describe a surface, and no page calls a client a "companion" of another one. The word for a world that stays in the world tabs is "kept".
- The iPad app is no special kind of client. It is a surface, and a layout with no `main` makes it a screen for the side streams.
- The entries `tab-next` and `tab-send` act on a pane tab. They get the names `pane-tab-next` and `pane-tab-send` in the change that adds `world-tab-keep`, so no entry uses the bare noun `tab`. The theme parts `tab`, `tab-focus` and `tab-unseen` style a world tab, and they are not entries.
- The key of a stored layout and of the presence record gets the id of a surface. That is a change of stored data, so it ships a migration, as the page [Stored data and safety](/contributing/stored-data/) asks.
- The configuration gets a place for the settings of one surface, after the layer of the device. The decision [Client layers](/decisions/client-layers/) holds the layers of today.
- The glossary gets an entry for each new term in the change that builds it.
