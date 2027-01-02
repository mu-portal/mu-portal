---
title: Glossary
description: The meaning of each term that mu and its pages use, such as a world, a stream, a pane, the current world, a surface and a device.
---

Each term on this page has one meaning, and the commands, the help and the pages of this site use it only in that meaning. The page [The client commands](/guides/commands/) lists the commands that use these terms. Three tables show how the terms relate, and each term has an entry below them. The last part lists the words that have a second meaning.

Some entries end with two more lines. "Not" names the terms that are easy to mix up with the entry. "Do not say" lists words that the project does not use for it, because they can mean something else.

## The game and its text

| Term | What it is | What it is part of |
|---|---|---|
| [game](#game) | One MUSH that you play on | The configuration |
| [character](#character) | Your login on one game | A game |
| [world](#world) | One character on one game | The server of `mu` |
| [world type](#world-type) | The kind of server software of a game | A game |
| [line](#line) | One line of text | One or more streams, and a world, except a notice about no world |
| [prompt](#prompt) | An unfinished last line of a game | A world |
| [stream](#stream) | A named set of lines | A world |
| [line rule](#line-rule) | A pattern that sends a line to streams, gives it a style, or notifies you about it | `global.toml`, a world type, a game or a character |
| [notice](#notice) | A line from the client about the client | The stream `notices` |
| [notification](#notification) | A message about a new line that you did not see | A client |
| [system line](#system-line) | A line about a world | A world |
| [echo line](#echo-line) | The row that shows a text that you sent | The stream `sent` |
| [event](#event) | One thing that happened in a world | The journal |
| [journal](#journal) | The file of all events | The server |

## Where mu runs

| Term | What it is | What it is part of |
|---|---|---|
| [server](#server) | The process that holds the connections to the games | The host |
| [host](#host) | The machine of the server | |
| [device](#device) | A machine, or an account on a machine | |
| [client](#client) | A program that shows your worlds and sends your text | A device |
| [surface](#surface) | One window of an app, or one running terminal client | A device |
| [client layer](#client-layer) | A file of settings for some clients | The configuration of the server |

## The parts of the screen

This table shows how the terms for the screen relate. Each term has an entry below.

| Term | What it is | What it is part of |
|---|---|---|
| [pane](#pane) | A rectangle | The screen |
| [block](#block) | What shows in a pane | A pane |
| [stack](#stack) | Two or more outputs | One pane |
| [output](#output) | A block | A pane |
| [editor](#editor) | A block | A pane |
| [draft](#draft) | The text that you did not send yet | An editor, in one world or for one conversation |
| [editor counts](#editor-counts) | Counts of the text of an editor | A line between two panes |
| [statusline](#statusline) | A block | A pane |
| [world tab row](#world-tab-row) | A row of tabs, the block `tabs` | A pane |
| [world tab](#world-tab) | A tab | The world tab row |
| [pane tab row](#pane-tab-row) | A row of tabs | A pane of outputs |
| [pane tab](#pane-tab) | A tab | A pane tab row |
| [status column](#status-column) | A column | An output, or the search view |
| [source bar](#source-bar) | A sign | The status column |
| [time divider](#time-divider) | A row above a line | An output |
| [mark](#mark) | The name of a key | A pane in arrange mode |
| [touch point](#touch-point) | A cell | A pane in arrange mode |

## game

A game is one MUSH that you play on, with its address and its [world type](#world-type). You give each game a short name, such as `alpha`, and that name is the first part of the [name](#name) of each [world](#world) on it. The file `games/<game>.toml` holds the settings of one game. The guide [The configuration files](/guides/configuration/) describes the files.

- Not: a [world](#world), which is one character on a game. Two characters on one game are two worlds.
- Not: the [server](#server), which is the process of `mu`.

## character

A character is your login on one [game](#game). You give it a short name, such as `aria`, and that name is the second part of the name of its [world](#world). The file of a character holds its login name and the reference to its password. The page [Your first world](/start/first-world/) adds one.

- Not: a person on the game. A line of another player comes from a person, and the guide [The configuration files](/guides/configuration/#the-names-of-players) tells how `mu` finds the name.

## world

A world is one [character](#character) on one [game](#game). Its [name](#name) comes from a person and has the form `<game>/<character>`, such as `alpha/aria`. A world also has an [id](#id), which `mu` gives it and which never changes. A rename changes only the name, so the lines and the history stay with the world. A world has one connection to its game, its own lines and its own history. The defined worlds are all worlds that the configuration of the server holds, connected or not, and `mu world list` shows them. `world-connect` and `world-disconnect` open and close the connection of a world. The guide [The configuration files](/guides/configuration/#add-and-remove-a-world) tells how to add one.

- Not: a [game](#game). Not a [world tab](#world-tab), which is the name of a world on the screen.
- Do not say: "character" or "connection" for the world itself.

## world type

A world type is the kind of server software of a [game](#game), such as `tinymux`, `aresmush` or `evennia`. It sets what differs between the kinds: the line break, the anti-idle command, the login and the [line rules](#line-rule). A game names its type with the field `extends`. The guide [The configuration files](/guides/configuration/#types-and-extends) lists the built-in types.

- Do not say: "type" alone where the text can also mean another type.

## name

A name is a word that a person chose for a thing, and the person can change it. A [game](#game), a [character](#character), a [world](#world), a [block](#block), a [stream](#stream), a [layout](#layout), a [line rule](#line-rule), a script and a [device](#device) each have a name, and so does a [surface](#surface). A command that acts on one of these things takes its name, and the screen shows the name. A rename, such as `mu world rename` or `block-rename`, changes the name, and the thing stays the same thing.

- Not: an [id](#id), which `mu` gave and which never changes.
- Do not say: "id" for a name.

## id

An id is a value that `mu` gives to a thing. No person chooses it, and it never changes. Today the [journal](#journal) has an id, each [event](#event) has one, each start of the [server](#server) has one, and each [world](#world) has one. You see an id only when you ask for it, such as the journal id that `mu journal backup` prints, or the id of a world that `mu world list --json` prints. No command takes an id. The decision [Ids and names](/decisions/ids-and-names/) gives the rule and the form of an id.

- Not: a [name](#name), which a person chose and can change. A [world](#world) and a [block](#block) each have a name, such as `alpha/aria` and `main`. A world has both: its name can change, and its id stays.
- Do not say: "id" for a name that a person chose.

## line

A line is one line of text in an [output](#output). A game sends it, you send it, or `mu` writes it. A line belongs to one [world](#world) and is in one or more [streams](#stream). Only a [notice](#notice) can be about no world. A long line takes several rows of a [pane](#pane), and it stays one line. The page [First run](/start/first-run/) shows the lines on the screen.

- Not: a row. A row is one row of cells of the screen.
- Not: a line of a [plan](#plan), which is a sentence that places a block.

## prompt

A prompt is an unfinished last line of a [game](#game). It shows as the last line of each output that shows the stream `main` of its world. An output of a set of worlds shows no prompt. A prompt is always in the stream `main`, and no [line rule](#line-rule) moves it. The guide [Layouts](/guides/layouts/#several-outputs) gives the rules.

## current world

The current world is the world in play. The [world tab row](#world-tab-row) shows its name in square brackets, and a layout with no world tab row has a current world too. The outputs of the layout show its lines, unless an output shows a set of worlds. A text that you send goes to the current world. If you name no world in a command that takes one, such as `world-connect`, the command acts on the current world. `world-next`, `world-prev` and `world-switch` change the current world. Each [surface](#surface) has its own current world. The page [First run](/start/first-run/) shows the screen.

- Not: the [focus](#focus), which is the place where the keys go.
- Do not say: "the world in focus", "the active world".

## focus

The focus is the place where the keys go: an editor of the layout, a modal or arrange mode. Only one place has the focus. `editor-next` gives the input focus to the next editor. The focus never names a world. The world in play is the [current world](#current-world). The guide [Layouts](/guides/layouts/#several-editors) describes the editors.

- Not: the [scroll keys](#scroll-keys), which move a pane and leave the focus where it is.
- Do not say: "focus" for a world, a pane or a tab.

## block

A block is one part of the screen: `tabs`, `output`, `editor` or `statusline`. Each block has a [name](#name). The default name is the kind of the block, but `main` for an output. `block-place`, `block-hide` and `block-size` change the blocks of the layout on the screen, and `block-rename` changes the name of one. The guide [Layouts](/guides/layouts/#the-blocks) lists the blocks.

- Not: a [pane](#pane), which is the place where a block shows. A hidden block has no pane.
- Do not say: "panel", "widget" for a block.

## pane

A pane is a rectangle of the screen that holds one block, or a [stack](#stack) of blocks. A block always takes its place in a pane, so a pane is where a block shows, and a block is what shows there. `pane-next` shows the next block of the stack of a pane. The guide [Layouts](/guides/layouts/#the-sentences) shows how a sentence makes a pane.

- Not: a [block](#block), which is what shows in a pane. Not a [modal](#modal), which is no part of the layout.
- Do not say: "panel", "window" for a pane.

## pane of the world

The pane of the world is the pane that the [scroll keys](#scroll-keys) move by default, that the [alert bar](#alert-bar) covers, and that returns to the bottom after you send a line. In a layout with `main`, it is the pane of `main`. The guide [Layouts](/guides/layouts/#a-second-screen) names it for a layout with no `main`.

## stack

A stack is two or more outputs that share one pane, as the sentence `output as channels with notices` makes. Only outputs stack. The [pane tab row](#pane-tab-row) shows a [pane tab](#pane-tab) for each output, and one output of the stack shows at a time. `pane-next` and a click on a tab of the stack change the block that shows. The guide [Layouts](/guides/layouts/#several-outputs) shows a stack.

- Not: a [group](#group), which puts the lines of one output in pane tabs. Not a pile of any blocks: an editor does not stack.
- Do not say: "tab group".

## tab

A tab is one name in a row of names, where square brackets mark the name that is in use. There are two kinds. A [world tab](#world-tab) names a world, and a [pane tab](#pane-tab) names a thing that a pane can show. The commands `pane-tab-next`, `pane-tab-prev` and `pane-tab-send` act on the pane tabs of a group. No command uses the word `tab` alone. If the kind is not clear from the text, write "world tab" or "pane tab". The guide [Layouts](/guides/layouts/#tabs-of-a-group) describes the pane tabs, and the page [First run](/start/first-run/) shows the world tabs.

- Not: a [pane](#pane) or a [block](#block). A tab is only a name that brings something to the screen.
- Do not say: "title", "header".

## world tab

A world tab is the name of one world in the [world tab row](#world-tab-row). The tab of the [current world](#current-world) is in square brackets, and a `*` after a name marks news that you did not see, such as a new line or a lost connection. The guide [The client configuration](/guides/client/#the-unseen-mark) lists the events that give the mark. `world-next`, `world-prev` and `world-switch` change the current world.

- Not: a [pane tab](#pane-tab), which changes what one pane shows.
- Do not say: "title", "world name" for the tab itself.

## unseen mark

The unseen mark is the `*` after the name of a [world tab](#world-tab). It says that the world has news that you did not see, such as a new line or a lost connection. The mark goes when the world becomes the [current world](#current-world), or when you see the news on another client, because the server keeps your [read positions](#read-position). A [quiet stream](#quiet-stream) gives no mark. The guide [The client configuration](/guides/client/#the-unseen-mark) lists the events that give the mark.

- Not: a [mark](#mark), which is a key in arrange mode.
- Do not say: "unread mark", "activity mark".

## world tab row

The world tab row is the row that lists the worlds, with one [world tab](#world-tab) for each. It is the [block](#block) `tabs`, and the built-in layout puts it on the first row of the screen. A layout has one at most. The part `world-tab-row` of [the theme](/guides/client/#the-theme) sets its style.

- Not: a [pane tab row](#pane-tab-row), which belongs to one pane and names what that pane can show.
- Do not say: "tab row" alone, "tab bar", "top row", "title row".

## pane tab

A pane tab is one name in a [pane tab row](#pane-tab-row). There are two sorts. A [stack](#stack) has one tab for each of its blocks, and a click on it shows that block. An [output](#output) with a group has its tabs after the sign ` | `. The tab `all` comes first, then one tab for each [stream](#stream) or each set of other persons of its lines. Such a tab shows only its part of the lines of the output. `pane-tab-next`, `pane-tab-prev` and a click on a tab of a group change the tab that shows. `pane-tab-send` sends a page to the persons of the tab that shows. The guide [Layouts](/guides/layouts/#tabs-of-a-group) describes the tabs of a group.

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

## editor counts

The editor counts are facts about the text of one [editor](#editor): its characters, words and lines, and the part of 1 MiB that it takes. They show on a line between two panes, beside their editor. The guide [The client configuration](/guides/client/#the-counts-of-an-editor) gives the rules.

- Not: the segment `typed` of the [statusline](#statusline), which counts only the characters of the editor with the input focus.

## status column

The status column is the first column of an [output](#output) and of the lines of the search view. Only the client writes in it. It shows the [source bar](#source-bar), or the sign `�` on a line of a game or of a script that lost a hidden character. The guide [The client configuration](/guides/client/#the-status-column) describes it.

- Not: the [statusline](#statusline), which is a block of one row.
- Do not say: "gutter".

## source bar

The source bar is the sign `▎` in the [status column](#status-column). It marks each row of a line that the game did not send: a system line, a notice, or a line that you or mu sent to the game. A line that a script of the server adds has no source bar, because it shows like a line of the game. The guide [The client configuration](/guides/client/#the-status-column) describes it.

- Not: the [unseen mark](#unseen-mark), which is on a world tab and not on a line.

## time divider

A time divider is a row that the client draws above a [line](#line) of an [output](#output), because time went by between that line and the line above it. It shows a new date, a reconnect of the [world](#world), or both. The guide [The client configuration](/guides/client/#time-dividers) gives the rules.

- Not: a [line](#line). The [journal](#journal) does not hold a time divider, and no command finds or copies it.
- Not: the divider or the rule between two panes, which you can drag.
- Do not say: "divider" alone, "separator".

## scroll keys

The scroll keys are the keys that scroll an output [pane](#pane), such as PageUp and Alt+Home. By default, they move the pane of the [current world](#current-world). `scroll-next` gives them to the next output pane, and the [pane tab row](#pane-tab-row) of that pane then shows its name in reverse. `pane-tab-next` and `pane-tab-prev` with no name step the tabs of the pane that has the scroll keys, if it has the tabs of a [group](#group). The scroll keys are not the [focus](#focus): the text that you type still goes to the editor. The guide [The client configuration](/guides/client/#the-scroll-of-a-pane) gives the rules.

- Not: the [focus](#focus). The text that you type still goes to the editor.
- Do not say: "scroll focus".

## mark

A mark is the key that picks a block in arrange mode, in uppercase, such as `A` or `F2`. Each pane shows the mark of its block in its center while the mode is on. A [stack](#stack) shows the mark of each of its blocks in its [pane tab row](#pane-tab-row). The marks follow the keys of the entries `arrange-pick-1` to `arrange-pick-26`, so a new key in `[keys.arrange]` gives a new mark. The guide [Layouts](/guides/layouts/#arrange-mode) shows the marks.

- Not: the [unseen mark](#unseen-mark), which is the `*` of a world tab.

## touch point

A touch point is one cell of a pane that a click runs in arrange mode, while a block is picked. An arrow, `▲`, `▼`, `◀` or `▶`, places the picked block on that side. The stack point `◆` puts the picked block in that pane, as a [stack](#stack). The guide [Layouts](/guides/layouts/#move-a-block-with-the-mouse) describes the touch points.

- Not: a [mark](#mark), which is the key of a block in arrange mode.
- Do not say: "drop zone", "hot spot".

## editor

An editor is the [block](#block) `editor`: the place where you type. A layout can hold up to four editors, and the [focus](#focus) is in one of them. A text that you send goes to the [current world](#current-world), unless the editor is bound to an output of pages. A bound editor sends a page to the persons of the pane tab in front of that output, and `editor-set` binds it. The target of an editor is where its text goes. `editor-send` sends the text, and `editor-next` gives the focus to the next editor. The guide [Layouts](/guides/layouts/#several-editors) describes several editors.

- Not: the [echo line](#echo-line), which shows each text that you sent.
- Do not say: "prompt" for the editor, "composer".

## draft

A draft is the text in an [editor](#editor) that you did not send yet, for one [world](#world). An editor that is bound to an output has one draft for each conversation. The [client](#client) saves it on the [device](#device), so it comes back after a restart of the client. The draft ends when you send the text or delete it. The command `draft-list` lists the drafts of the device, from each of its surfaces. To pull a draft is to move it from that list into the editor with the input focus. The guide [The client configuration](/guides/client/#the-drafts) describes the drafts.

- Not: the [history](#history), which holds the texts that you sent. The server keeps the history, and the client keeps a draft.

## group

A group is the field `group` of an [output](#output). It puts the lines of the output in [pane tabs](#pane-tab): one for each [stream](#stream), or one for each set of other persons. The first tab is `all`. The guide [Layouts](/guides/layouts/#tabs-of-a-group) describes the tabs of a group.

- Not: a [stack](#stack), which puts several blocks in one pane.
- Not: a group of the help, which holds the entries of some nouns.

## modal

A modal is a box that the client draws over its panes, such as the help, the list of commands or the search view. While a modal is open, the keys of `[keys]` do not apply, and the table `[keys.modal]` binds its keys. The completion menu is a modal too, and the table `[keys.completion]` binds its keys. The guide [The client configuration](/guides/client/#the-keys-table) describes the tables.

- Not: a [pane](#pane). A modal is not part of the layout.
- Do not say: "dialog", "popup".

## confirm box

The confirm box is the box that asks whether to leave the [client](#client). A key of the [entry](#entry) `client-quit` opens it, and it names the texts that the quit loses. The table `[keys.confirm]` binds the keys that answer. The guide [The client configuration](/guides/client/#leave-the-client) describes it.

- Not: a [modal](#modal), whose keys come from another table. The confirm box closes an open modal.
- Do not say: "dialog", "prompt" for the box.

## search view

The search view is a [modal](#modal), as wide as the screen, that shows the lines of one world in the order of the [journal](#journal). A search text finds and marks lines in it, and a [quote](#quote) starts there. `search-open` opens it. The guide [The client configuration](/guides/client/#the-search-view) describes it.

- Not: the history search, which finds a text that you typed.

## arrange mode

Arrange mode is the state of the client in which you move, stack, add, hide and resize the blocks, with the keys or with the mouse. `arrange-start` starts it. The client saves nothing before you press Ctrl+S. While a stream shows in no pane, the mode names it in the row above the last row. The guide [Layouts](/guides/layouts/#arrange-mode) describes it.

## plan

A plan is the ordered list of the lines of a layout. Each line places one block with a sentence, such as `editor below main`. `plan-show` shows the numbered lines, and `plan-insert`, `plan-edit` and `plan-delete` change them. The guide [Layouts](/guides/layouts/#the-sentences) describes the sentences.

- Not: a [layout](#layout), which is a plan with its quiet streams and the tables of its outputs.
- Not: a plan of a project. In `mu`, a plan only places blocks.

## layout

A layout is a [plan](#plan) with its quiet streams and the tables of its outputs. It gives the screen its shape. The built-in layout is `default`, and you can write your own. `layout-use`, `layout-use-world`, `layout-save` and `layout-forget` choose and keep layouts. The guide [Layouts](/guides/layouts/) describes them.

- Not: a [plan](#plan), which is only the list of the sentences. Not the theme, which sets the colors and the signs.
- Do not say: "preset".

## output

An output is a [block](#block) that shows the lines of one or more [streams](#stream). An output that the plan gives no name has the name `main`, and a layout can leave it out. `output-set` sets the streams that an output shows or leaves out. It also sets the worlds whose lines the output shows in one pane, and the group that gives it [tabs](#tab). The guide [Layouts](/guides/layouts/#several-outputs) describes the outputs.

- Not: a [pane](#pane), which is the place of an output. Not a [stream](#stream), which is what an output shows.
- Do not say: "window", "buffer" for an output.

## stream

A stream is a named set of lines. The lines of a world are in the stream `main`, and the notices of the client are in the stream `notices`. The [line rules](#line-rule) of the server send a line of a game to other streams. The rules in use decide this for each line, also for a line that the [journal](#journal) already holds. An [output](#output) shows the streams that it names. If no output shows a stream, the stream gives a notice, unless `quiet-set` names it. The guide [The configuration](/guides/configuration/#line-rules) describes the line rules.

- Not: an [output](#output). A stream holds lines, and an output shows them. Two outputs can show one stream.
- Not: a channel of a game. A [line rule](#line-rule) can send the lines of the channels to a stream, and the stream is then only a name for that set.

## line rule

A line rule is a pattern that sends a line of a game to one or more [streams](#stream). It can also give a style to the line or to the text that it matches, and it can say whether the line is an [IC line](#ic-line). With the action `notify`, it gives you a [notification](#notification) about a new line. A line that no rule sends elsewhere is in the stream `main`. A changed rule also moves the lines that the [journal](#journal) already holds. The file `global.toml`, a [world type](#world-type), a game and a character can each hold line rules. The guide [The configuration files](/guides/configuration/#line-rules) describes them.

- Do not say: "trigger", "stream rule".

## IC line

An IC line is a line of a game that is in character, so it is a part of a scene. A page, a line of a channel, the text of a login and the answer to a command are no IC lines. A [line rule](#line-rule) can take a line out. The [search view](/guides/client/#the-search-view) can show only the IC lines. The guide [The configuration files](/guides/configuration/#ic-lines) gives the whole definition.

- Not: each line in the [stream](#stream) `main`, which also holds the replies of the game.
- Do not say: "scene line", "pose line".

## quiet stream

A quiet stream is a [stream](#stream) that gives no notice when no output shows it, and that gives no [unseen mark](#unseen-mark). The list `quiet` of a layout names its quiet streams, and `quiet-set` changes the list. The guide [Layouts](/guides/layouts/#quiet-streams) describes them.

## notice

A notice is a line from the client about the client itself, such as a refused send or a bad command. It has a level: info, warning or error. A notice is in the stream `notices`. The guide [The client configuration](/guides/client/#notices) tells where each level shows.

- Not: a [system line](#system-line), which is about a world. Not a [notification](#notification), which can use a notice to show its text.
- Do not say: "message", "alert" for a notice. The [alert bar](#alert-bar) is the row that shows a warning or an error.

## notification

A notification tells you about a new line of a game that you did not see. A [line rule](#line-rule) with the action `notify` chooses the lines and the ways: a [notice](#notice) in the client, the bell of the terminal or a notification of the desktop. The guide [The client configuration](/guides/client/#notifications) tells when a notification shows.

- Not: the [unseen mark](#unseen-mark), which shows on a world tab and needs no rule.

## system line

A system line is a line about a [world](#world), such as a connect or a disconnect. It starts with the sign 🔌, and the theme can change that sign. The guide [The client configuration](/guides/client/#notices) describes it.

- Not: a [notice](#notice), which is about the client itself. Not a line of the game.

## alert bar

The alert bar is one row over the first row of the lines of the [pane of the world](#pane-of-the-world). It shows a warning for 10 seconds. It shows an error until you dismiss it with Esc, or until a newer warning or error of that world replaces it. The guide [The client configuration](/guides/client/#notices) gives the rules.

- Not: the [statusline](#statusline), which shows facts about the current world.

## echo line

The echo line is the row that shows each text that you send, after `> `. It is in the stream `sent`, and the built-in layout shows that stream in no pane. The guide [The client configuration](/guides/client/#the-echo-line) tells how to show it.

- Not: the [editor](#editor), where you type the text.

## event

An event is one thing that happened in a [world](#world): a line from the game, a text that you sent, or a change of state such as a connect. Each event has a number, a time and its [streams](#stream). An event can also hold metadata, which is what `mu` knows about the event and cannot read from its text, such as that a line answers a hidden command. The server writes each event to the [journal](#journal). The decision [Structured journal](/decisions/structured-journal/) describes the events.

- Not: a key press or a mouse action in the client.

## journal

The journal is the file where the [server](#server) records each [event](#event) of each world. The lines of the worlds that a client shows, the history of your texts and the search all come from it. The guide [The server process](/guides/server/#the-journal) tells where the file is, and the guide [Back up the journal](/guides/journal-backup/) tells how to copy and restore it.

- Do not say: "log file" for the journal. `mu` writes no log file of a world, and the log of a world is its lines in the journal.
- Not: the log of the server, which is the file `server.log` with the output of the server process.

## history

The history is the list of the texts and the commands that you typed in one [world](#world). The server keeps it in the [journal](#journal), so each client has the same history of a world. The editors of a world share it, but an editor that is bound to an output takes only the texts of the conversation in front. `history-search` finds a text in it. The guide [The client configuration](/guides/client/#the-history-search) describes the search.

- Not: the lines of a world. Those are its log.

## paced send

A paced send sends several texts to one world, one after the other, with a wait between them. A [quote](#quote) goes as a paced send. A world has one paced send at a time, and `editor-send-stop` stops it. The guide [The client configuration](/guides/client/#during-a-send) describes it.

- Not: a paste, which puts text in the editor and sends nothing.

## quote

A quote is a set of lines of the log of a world that you send back to its game. You mark the lines in the search view, and the review step shows what goes. The header of a quote is a text that goes before its lines, and the footer is a text that goes after them. The configuration of a world sets both. `search-quote-open` and `search-quote-preview` make a quote. The guide [The client configuration](/guides/client/#a-quote-of-the-log) tells how to send one.

- Not: a paste. A quote takes its lines from the log, and a paste takes its text from the clipboard.
- Not: a [paced send](#paced-send), which sends the lines of a quote one after the other.

## entry

An entry is one thing that the client can do, such as `world-next`. Its name is a noun, then a verb, then an optional detail. You run an entry with one of its keys, from the list of commands, or as a [command](#command). The page [The client commands](/guides/commands/) lists each entry.

- Not: a binding, which is one line of `[keys]` that gives a key to an entry.

## command

A command is a line that starts with `/` and the name of an [entry](#entry), such as `/world-switch beta/bryn`. You type it in an [editor](#editor), and the client runs the entry. The line itself does not go to the game. A line that starts with `//` goes to the game with one `/`. The page [The client commands](/guides/commands/) lists the commands.

- Not: a command of the game, such as `look`. A text with no `/` at its start goes to the game.
- Not: a subcommand of `mu` in the shell, such as `mu world list`.

## key context

A key context is the state of the client in which a table of keys applies, such as the panes, a [modal](#modal) or [arrange mode](#arrange-mode). A key runs an [entry](#entry) only in the contexts of that entry. The page [The client commands](/guides/commands/#the-key-contexts) lists the contexts.

## key sequence

A key sequence is two to four keys that you press one after the other to run one [entry](#entry). The default sequences start with Ctrl+G, and the tables write that first key as `leader`, as in `leader w n`. The guide [The client configuration](/guides/client/#key-sequences) describes them.

## secret reference

A secret reference is a short text that names the place of a secret, such as `env:ARIA_PW`. A file of `mu` holds only the reference, never the password. The server reads the secret when a world connects. The guide [Secrets and passwords](/guides/secrets/) lists the forms of a reference.

## server

The server is the process that `mu server` runs. It holds the connection to each game, the configuration and the [journal](#journal). A [client](#client) reaches it only through its API, and it stays up when no client runs, so your worlds stay connected. One server serves one person. The guide [The server process](/guides/server/) describes it.

- Not: a [game](#game). Not the [host](#host), which is the machine.

## host

The host is the machine that the [server](#server) runs on. Only the host can add a [device](#device). A client on the host needs no [pairing](#pairing). The guide [Devices on other machines](/guides/devices/) describes the host and the devices.

- Not: the field `host` of a game file, which is the address of the game.

## client

A client is a program that shows your worlds and sends your text through the [server](#server). The terminal client, which `mu client` starts, is the only one today. A client holds no configuration file and no log of its own: it gets both from the server. The page [The client](/start/client/) shows the terminal client.

- Not: a [device](#device), which is the machine. Not a [surface](#surface), which is one window or one running terminal client. A client with no layout, such as a verb of `mu`, is no surface.

## surface

A surface is one window of an app, or one running `mu client` in a terminal. Each surface of a terminal has a name. Each surface uses one [layout](#layout) and has its own [current world](#current-world), so two surfaces can show two worlds at one time. The server keeps the layout and the current world, and a new start of the client with the same name brings them back. `mu client` runs the surface `default` of its [device](#device), and `mu client --surface <name>` runs another one. One client runs a surface at a time. `mu surface list` shows the surfaces. A surface belongs to no world: its outputs choose the streams and the worlds that it shows. A line that you saw on one surface counts as seen on each other one. The decision [Surfaces](/decisions/surfaces/) gives the model.

- Not: a [device](#device). One device can run several surfaces. Not a [client](#client), which is the program.
- Do not say: "companion", or that a surface is "pinned" to a world or "follows" another one. A surface has no mode.

## client layer

A client layer is a file in the directory `clients/` of the configuration of the server. It sets some fields for some clients: for every client, for each client of one kind, for each client on one OS, for each client on one [device](#device), or for one [surface](#surface). A field takes its value from the last layer that sets it. For the layer of a device or of a surface, `mu device set` and `mu surface set` change one field, and `mu device get` and `mu surface get` print the value in effect. The guide [The client configuration](/guides/client/#the-client-layers) lists the layers.

- Not: the layers of a world, which are the files that give a world its settings: `global.toml`, the types, the game and the character.

## device

A device is a machine, or an account on a machine, that a client runs on. It has an id that never changes, which picks its [client layer](#client-layer), and a name that `mu device rename` changes. The [host](#host) is one device, and each client on the socket of the server runs on it. A device on another machine must have a [pairing](#pairing) with the server before it can connect. `mu device list` shows the host and the paired devices, and `mu device revoke` removes a paired device. The guide [Devices on other machines](/guides/devices/) describes them.

- Not: a [client](#client), which is the program. Not a [surface](#surface): one device can run several surfaces.
- Not: the [host](#host), which is the machine of the server. The host is a device too, after a client first ran on it or a verb first wrote its settings.

## attached

A [device](#device) is attached while `mu client` runs on it and has a connection to the server. A device that is not attached shows the time of its last use in `mu device list`. Another verb, such as `mu world list`, does not attach a device, and a device with the [scope](#scope) `read` never attaches. The decision [Presence](/decisions/presence/) gives the rules.

- Not: connected. A [world](#world) is connected to its game, and a device is attached to the server.
- Do not say: "online", "logged in" for a device.

## read position

A read position is the number of the last event that you saw in one [stream](#stream) of one world. The server keeps the read positions of each [device](#device), and the highest of them as yours. A world shows `*` for news after your read position, until you visit the world on that client. The guide [The client configuration](/guides/client/#when-a-line-counts-as-seen) tells when a line counts as seen.

- Not: the scroll position of a pane, which each pane of each client keeps for itself.
- Do not say: "bookmark".

## scope

A scope is the set of the calls that the server allows a client: `read`, `play` or `owner`. Each scope allows all of the scope before it. A client on the machine of the server has the scope `owner`. A paired [device](#device) has the scope that `mu pair --scope` gave it. The guide [Devices on other machines](/guides/devices/#choose-what-a-device-can-do) lists what each scope allows.

- Not: the scope of a variable or of a rule. In `mu`, a scope is only what a client may do.
- Do not say: "role", "permission" for a scope.

## pairing

A pairing is the step that makes a [device](#device) known to a server: `mu pair` on the host shows a link, `mu join` on the device takes it, and the owner compares a code. After it, the server knows the key of the device, and the device knows the key of the server. The guide [Devices on other machines](/guides/devices/#pair-a-device) shows the steps.

- Not: a login. A pairing makes a device known one time, and the device then connects with its key.
- Not: [attached](#attached), which says that a client of the device runs now.

## relay

A relay is a server on the internet that helps a [device](#device) and the server of `mu` to find each other. If the two have no direct path, it carries their encrypted bytes. It cannot read them. The field `relays` of `server.toml` names the relays. The guide [Devices on other machines](/guides/devices/#the-relays) describes them.

- Not: the [server](#server) of `mu`. A relay holds no world and no line.
- Do not say: "proxy" for a relay.

## Words with a second meaning

Each of these words has a second meaning somewhere in `mu` or on this site. Where the text does not make the meaning clear, use the longer form.

| Word | First meaning | Second meaning | Longer form |
|---|---|---|---|
| command | A [command](#command) of the client | A command of the game, such as `look`, and a subcommand of `mu` | "client command", "command of the game" |
| entry | An [entry](#entry) of the client | One line of a table of the configuration, and one text of the history | "entry of the table", "text of the history" |
| focus | The [focus](#focus) of the keys | The focus of the terminal window, which the field `terminal-focus` of the table `[seen]` names | "the focus of the terminal" |
| layer | A [client layer](#client-layer) | A file that gives a world its settings, and a layer of the code of a client, from the wire to the screen | "client layer", "the layers of a world", "layer of the client core" |
| log | The lines of a world in the [journal](#journal) | The log of the server, which is the file `server.log` | "log of the world", "log of the server" |
| leader | The first key of a [key sequence](#key-sequence) | The sign at the start of a notice or of a system line, which the theme sets | "leader key", "the leader of a notice" |
| line | A [line](#line) of text | A sentence of a [plan](#plan) | "line of the plan" |
| mark | A [mark](#mark) of arrange mode | The [unseen mark](#unseen-mark), the other signs around the label of a world tab, and the marked lines of the search view | "unseen mark", "marked line" |
| rule | A [line rule](#line-rule) | A line that the client draws between two panes | "line rule", "rule between two panes" |
| tab | A [world tab](#world-tab) | A [pane tab](#pane-tab) | "world tab", "pane tab" |
| verb | The second part of the name of an [entry](#entry) | A subcommand of `mu` in the shell, such as `mu client` | "verb of `mu`" |
| server | The [server](#server) of `mu` | The software of a game, as in "MUSH server" | "the server of `mu`", "the software of the game" |
| host | The [host](#host) of the server | The address of a game, in the field `host` | "the host of the server", "the address of the game" |
| group | A [group](#group) of an output | A group of the help | "group of the help" |
