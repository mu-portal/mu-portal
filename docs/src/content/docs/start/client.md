---
title: The client
description: The keys, the commands and the mouse of the terminal client, with links to the guides.
sidebar:
  order: 4
---

This page lists the keys of `mu client` that you need on the first day, and tells how to scroll, copy and run a command. The guides hold the rest: [The client configuration](/guides/client/), [The layout of the client](/guides/layouts/) and [The client commands](/guides/commands/).

## The keys

| Key | Action |
|---|---|
| Enter | Sends the text of the pose editor to the current world, and returns its lines to the bottom |
| Ctrl+J | Inserts a line break in the pose editor |
| PageUp | Scrolls the lines back by the height of the pane less one row |
| PageDown | Scrolls the lines forward by the height of the pane less one row |
| Alt+S | Gives the scroll keys, such as PageUp and Alt+Home, to the next output pane |
| Alt+period, Alt+comma | Shows the next [pane tab](/glossary/#pane-tab) of an output with a group, or the tab before. The key takes the pane with the scroll keys, or the first pane with such tabs |
| Alt+Right, Alt+Down | Switches to the next world |
| Alt+Left, Alt+Up | Switches to the world before |
| Ctrl+G, then W, then 1 to 9 | Switches to the world at that place of the world tab row |
| Up, Down, Ctrl+P, Ctrl+N | Walks through the texts that you sent to the current world. In a pose of more than one line, the key first moves the cursor to the first or the last line |
| Ctrl+R | Searches the texts that you sent to the current world, for the words that you type, in their order. Enter puts the selected text in the pose editor |
| Ctrl+F | Searches the lines of the current world in the journal, also the lines of an earlier day, for the words that you type, in their order. Enter shows the selected line among the lines around it |
| Esc | Dismisses the warning or the error in the alert bar |
| Alt+Home, Alt+End | Scrolls the lines to the oldest line, or back to the bottom |
| Ctrl+C, Ctrl+D | Quits the client when you press the key two times within 2 seconds. The first press shows a hint. The server and its worlds keep running. If lines are not sent yet, the hint also shows their count, and the second press drops them. |

The [input editor decision](/decisions/input-editor/) lists the other keys of the pose editor. The guide [The client configuration](/guides/client/) tells how to change the keys.

A text that starts with `/` is a client command, for example `/world-switch beta/bryn` or `/client-quit`. The command `/help-toggle` lists each command and each key. To send a text that starts with `/` to the game, start it with `//`.

Each step of the mouse wheel scrolls the pane under the pointer by 3 rows. When the lines do not fit, a scroll bar shows in the last column. If you scroll back, new lines do not move the rows on the screen. The mark `↓` at the end of the scroll bar then tells that newer lines are below. If you scroll forward to the newest line, the pane follows new lines again. Each world keeps its own scroll position when you switch worlds. The part [The scroll of a pane](/guides/client/#the-scroll-of-a-pane) tells how to scroll a layout with more than one output.

To copy text, drag over it with the left mouse button. The client shows the selection in reverse. When you release the button, the client sends the text to the clipboard of the terminal with an OSC 52 sequence. A click with no drag clears the selection. Rex takes the copy with no setting, but only from the pane in focus.

The client reads the mouse, so a plain drag does not make a selection of the terminal. In Rex, hold Shift while you drag to select text with the terminal.

When a world that is not the current world gets news, such as a line of the game that an output shows, its tab shows `*` after its name. An [anti-idle line](/guides/configuration/#connect-keepalive-anti-idle-and-reconnect) of the server gives no mark. The mark goes when that world becomes the current world. If you run a client on another screen or device too, the mark also goes there when you read the lines here. The guide [The client configuration](/guides/client/#the-unseen-mark) lists the events that give the mark, and tells when a line counts as seen.
