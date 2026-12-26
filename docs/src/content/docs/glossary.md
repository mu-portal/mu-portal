---
title: Glossary
description: The meaning of each term that the commands of mu use, such as the current world, the focus, a block, a pane and a device.
---

Each term on this page has one meaning, and the commands, the help and the guides use it only in that meaning. The page [The client commands](/guides/commands/) lists the commands that use these terms.

Some entries end with two more lines. "Not" names the terms that are easy to mix up with the entry. "Do not say" lists words that the project does not use for it, because they can mean something else.

## The parts of the screen

This table shows how the terms for the screen relate. Each term has an entry below.

| Term | What it is | What it is part of |
|---|---|---|
| [pane](#pane) | A rectangle | The screen |
| [block](#block) | What shows in a pane | A pane |
| [stack](#stack) | Two or more blocks | One pane |
| [output](#output) | A block | A pane |
| [statusline](#statusline) | A block | A pane |
| [world tab row](#world-tab-row) | A row of tabs, the block `tabs` | A pane |
| [world tab](#world-tab) | A tab | The world tab row |
| [pane tab row](#pane-tab-row) | A row of tabs | A pane of outputs |
| [pane tab](#pane-tab) | A tab | A pane tab row |
| [status column](#status-column) | A column | An output, or the search view |
| [source bar](#source-bar) | A sign | The status column |
| [mark](#mark) | The name of a key | A pane in arrange mode |
| [touch point](#touch-point) | A cell | A pane in arrange mode |

## current world

The current world is the world in play: the world whose name is in square brackets on the top row. The outputs of the layout show its lines, unless an output shows a set of worlds. A text that you send goes to the current world. If you name no world in a command that takes one, such as `world-connect`, the command acts on the current world. `world-next`, `world-prev` and `world-switch` change the current world. The page [First run](/start/first-run/) shows the screen.

## focus

The focus is the place where the keys go: an editor of the layout, a modal or arrange mode. Only one place has the focus. `editor-next` gives the input focus to the next editor. The focus never names a world. The world in play is the [current world](#current-world). The guide [Layouts](/guides/layouts/#several-editors) describes the editors.

## block

A block is one part of the screen: `tabs`, `output`, `editor` or `statusline`. Each block has an id, such as `main` for the first output. `block-place`, `block-hide` and `block-size` change the blocks of the layout on the screen, and `block-rename` changes the id of one. The guide [Layouts](/guides/layouts/#the-blocks) lists the blocks.

## pane

A pane is a rectangle of the screen that holds one block, or a [stack](#stack) of blocks. A block always takes its place in a pane, so a pane is where a block shows, and a block is what shows there. `pane-next` shows the next block of the stack of a pane. The guide [Layouts](/guides/layouts/#the-sentences) shows how a sentence makes a pane.

## stack

A stack is two or more blocks that share one pane, as the sentence `output as channels with notices` makes. The [pane tab row](#pane-tab-row) shows a [pane tab](#pane-tab) for each block, and one block of the stack shows at a time. `pane-next` and a click on a tab of the stack change the block that shows. The guide [Layouts](/guides/layouts/#several-outputs) shows a stack.

## tab

A tab is one name in a row of names, where square brackets mark the name that is in use. There are two kinds. A [world tab](#world-tab) names a world, and a [pane tab](#pane-tab) names a thing that a pane can show. The commands `tab-next` and `tab-send` act on the pane tabs of a group. If the kind is not clear from the text, write "world tab" or "pane tab".

- Not: a [pane](#pane) or a [block](#block). A tab is only a name that brings something to the screen.
- Do not say: "title", "header".

## world tab

A world tab is the name of one world in the [world tab row](#world-tab-row). The tab of the [current world](#current-world) is in square brackets, and a `*` after a name marks news that you did not see, such as a new line or a lost connection. The guide [The client configuration](/guides/client/#the-unseen-mark) lists the events that give the mark. `world-next`, `world-prev` and `world-switch` change the current world.

- Not: a [pane tab](#pane-tab), which changes what one pane shows.
- Do not say: "title", "world name" for the tab itself.

## world tab row

The world tab row is the row that lists the worlds, with one [world tab](#world-tab) for each. It is the [block](#block) `tabs`, and the built-in layout puts it on the first row of the screen. A layout has one at most. The part `world-tab-row` of [the theme](/guides/client/#the-theme) sets its style.

- Not: a [pane tab row](#pane-tab-row), which belongs to one pane and names what that pane can show.
- Do not say: "tab row" alone, "tab bar", "top row", "title row".

## pane tab

A pane tab is one name in a [pane tab row](#pane-tab-row). There are two sorts. A [stack](#stack) has one tab for each of its blocks, and a click on it shows that block. An [output](#output) with a group has its tabs after the sign ` | `. The tab `all` comes first, then one tab for each [stream](#stream) or each set of other persons of its lines. Such a tab shows only its part of the lines of the output. `tab-next` and a click on a tab of a group change the tab that shows. `tab-send` sends a page to the persons of the tab that shows. The guide [Layouts](/guides/layouts/#tabs-of-a-group) describes the tabs of a group.

- Not: a [world tab](#world-tab), which changes the current world.
- Do not say: "title", "pane title".

## pane tab row

A pane tab row is the first row of a [pane](#pane) of outputs, above its lines. It holds the [pane tabs](#pane-tab) of the pane. If the pane holds one block, the row shows the name of that block. If the layout has only one output, the row shows only if that output has a group. The part `pane-tab-row` of [the theme](/guides/client/#the-theme) sets its style.

- Not: the [world tab row](#world-tab-row), which lists the worlds and belongs to no output.
- Do not say: "title row", "title bar", "pane title", "tab row" alone.

## statusline

The statusline is the [block](#block) `statusline`: one row of short facts about the [current world](#current-world), such as its name and its state. The built-in layout puts it on the last row of the screen. The guide [The client configuration](/guides/client/#the-statusline) tells how to choose what it shows.

- Not: the [status column](#status-column), which marks the lines of an output. Not the last row of arrange mode, which shows the keys of that mode.
- Do not say: "status bar", "status row", "footer".

## status column

The status column is the first column of an [output](#output) and of the lines of the search view. Only the client writes in it. It shows the [source bar](#source-bar), or the sign `�` on a line of a game or of a script that lost a hidden character. The guide [The client configuration](/guides/client/#the-status-column) describes it.

## source bar

The source bar is the sign `▎` in the [status column](#status-column). It marks each row of a line that the game did not send: a system line, a notice, or a line that you or mu sent to the game. A line that a script of the server adds has no source bar, because it shows like a line of the game.

## scroll keys

The scroll keys are the keys that scroll an output [pane](#pane), such as PageUp and Alt+Home. By default, they move the pane of the [current world](#current-world). `scroll-next` gives them to the next output pane, and the title row of that pane then shows its name in reverse. The scroll keys are not the [focus](#focus): the text that you type still goes to the editor. The guide [The client configuration](/guides/client/#the-scroll-of-a-pane) gives the rules.

## mark

A mark is the key that picks a block in arrange mode, in uppercase, such as `A` or `F2`. Each pane shows the mark of its block in its center while the mode is on. A [stack](#stack) shows the mark of each of its blocks in its title row. The marks follow the keys of the entries `arrange-pick-1` to `arrange-pick-26`, so a new key in `[keys.arrange]` gives a new mark. The guide [Layouts](/guides/layouts/#arrange-mode) shows the marks.

## touch point

A touch point is one cell of a pane that a click runs in arrange mode, while a block is picked. An arrow, `▲`, `▼`, `◀` or `▶`, places the picked block on that side. The stack point `◆` puts the picked block in that pane, as a [stack](#stack). The guide [Layouts](/guides/layouts/#move-a-block-with-the-mouse) describes the touch points.

## plan

A plan is the ordered list of the lines of a layout. Each line places one block with a sentence, such as `editor below main`. `plan-show` shows the numbered lines, and `plan-insert`, `plan-edit` and `plan-delete` change them. The guide [Layouts](/guides/layouts/#the-sentences) describes the sentences.

## layout

A layout is a [plan](#plan) with its quiet streams and the tables of its outputs. It gives the screen its shape. The built-in layout is `default`, and you can write your own. `layout-use`, `layout-use-world`, `layout-save` and `layout-forget` choose and keep layouts. The guide [Layouts](/guides/layouts/) describes them.

## output

An output is a [block](#block) that shows the lines of one or more [streams](#stream). The first output has the id `main`. `output-set` sets the streams that an output shows or leaves out. It also sets the worlds whose lines the output shows in one pane, and the group that gives it [tabs](#tab). The guide [Layouts](/guides/layouts/#several-outputs) describes the outputs.

## stream

A stream is a named set of lines. The lines of a world are in the stream `main`, and the notices of the client are in the stream `notices`. The line rules of the server send a line of a game to other streams. An [output](#output) shows the streams that it names. If no output shows a stream, the stream gives a notice, unless `quiet-set` names it. The guide [The configuration](/guides/configuration/#line-rules) describes the line rules.

## quote

A quote is a set of lines of the log of a world that you send back to its game. You mark the lines in the search view, and the review step shows what goes. The header of a quote is a text that goes before its lines, and the footer is a text that goes after them. The configuration of a world sets both. `search-quote-open` and `search-quote-preview` make a quote. The guide [The client configuration](/guides/client/#a-quote-of-the-log) tells how to send one.

## device

A device is a machine, or an account on a machine, that a client runs on. It has a device name, which picks its client layer. A device on another machine than the server must have a [pairing](#pairing) with the server before it can connect. `mu device list` shows the paired devices and the clients on the host. `mu device revoke` removes a paired device, and `mu device forget` removes the record of a client on the host. The guide [Devices on other machines](/guides/devices/) describes them.

## attached

A [device](#device) is attached while `mu client` runs on it and has a connection to the server. A device that is not attached shows the time of its last use in `mu device list`. Another verb, such as `mu world list`, does not attach a device, and a device with the [scope](#scope) `read` never attaches. The decision [Presence](/decisions/presence/) gives the rules.

## read position

A read position is the number of the last event that you saw in one [stream](#stream) of one world. The server keeps the read positions of each [device](#device), and the highest of them as yours. A world shows `*` for news after your read position, until you visit the world on that client. The guide [The client configuration](/guides/client/#when-a-line-counts-as-seen) tells when a line counts as seen.

## scope

A scope is the set of the calls that the server allows a client: `read`, `play` or `owner`. Each scope allows all of the scope before it. A client on the machine of the server has the scope `owner`. A paired [device](#device) has the scope that `mu pair --scope` gave it. The guide [Devices on other machines](/guides/devices/#choose-what-a-device-can-do) lists what each scope allows.

## pairing

A pairing is the step that makes a [device](#device) known to a server: `mu pair` on the host shows a link, `mu join` on the device takes it, and the owner compares a code. After it, the server knows the key of the device, and the device knows the key of the server. The guide [Devices on other machines](/guides/devices/#pair-a-device) shows the steps.

## relay

A relay is a server on the internet that helps a [device](#device) and the server of `mu` to find each other. If the two have no direct path, it carries their encrypted bytes. It cannot read them. The field `relays` of `server.toml` names the relays. The guide [Devices on other machines](/guides/devices/#the-relays) describes them.
