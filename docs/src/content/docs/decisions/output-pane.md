---
title: Output pane
description: The output pane is a ratatui widget over a chunked line store, and it wraps only the lines on screen.
sidebar:
  order: 16
---

## Decision

The output pane of the terminal client is a ratatui widget. It does not write to the terminal directly.

The pane keeps its scroll position as an anchor: a line and a byte in that line. The top row of the screen is the row that holds the anchor byte. If the [time divider](/glossary/#time-divider) above that line is the top row, the anchor says so with a flag. A resize wraps only the lines on the screen again. The pane keeps no index of rows for the whole store. A scroll bar shows the position as a fraction of the lines, not of the rows.

The line store has this shape:

- The store keeps lines in chunks of a fixed number of lines. A line id is absolute and never used again, so a position stays valid after the store drops its oldest chunks.
- A chunk holds the text of its lines in one string, the style spans in one list, one small record for each line, and a table of styles. The record holds the end of the text, the end of the spans, the kind of the line, its owner and whether a hidden character was left out.
- A style span is two byte offsets and an id in the table of styles of its chunk. A dropped chunk frees its styles with its lines, so a pane has no limit of styles, and its memory follows the lines that it holds. A style that many chunks use is there one time for each chunk. At the arrival of a line, the client converts its game colors to spans. The text holds no control characters and no hidden characters.
- An image is one line of its own. Until the terminal holds the picture, and after a failure, it is one row with the URL. With the picture, it takes a fixed number of rows at every width. It is never wrapped.
- A selection is a pair of logical positions, a line and a byte. A copy gives the lines of the game, not the wrapped rows. The copy goes to the clipboard through OSC 52.

The pane shows an image with kitty unicode placeholders and a virtual placement. Each placeholder cell carries its row mark and its column mark, and the image id is the foreground color. The decision [Inline images](/decisions/inline-images/) says where the pictures come from.

The first column of the pane is the status column, and the lines take the columns to the right of it. The client alone writes in that column. The source bar `▎` marks each row of a line that the game did not send. The sign `�` marks each row of a line of a game that lost a hidden character. A line without either sign is a line of a game with no hidden character. The search view has the same column.

An image line can change its number of rows when its picture comes or goes. A pane at the bottom stays there, and a scrolled pane keeps its top line. If the image line is the top line, its first row becomes the top row. For a selection, an image line is one unit, and its copy is the URL.

## Reason

The spike measured each part with one million lines. The store held them in less memory than twice the text. A wrap of all lines took more than one frame, so a row index for the whole store must not be on the resize path. A wrap of only the lines on the screen took a small part of one frame.

The ratatui widget used more processor time than direct writes, but both used a small part of one frame. If nothing on the screen changes, ratatui writes nothing. ratatui also lets the pane share the screen with the input line, the status line and other panes. Placeholder cells pass through the ratatui buffer without a change. A cell holds a string, and the diff writes each changed cell with both marks, so each cell finds its place in the image.

A game can send every character that the client uses in a line of its own, with the same colors. So no leader and no style can prove who wrote a line. A place on the screen can, if the text of a game never reaches it. One column is the smallest such place, and it costs each pane one column of text. The column also has room for the sign of a hidden character, which would change the text of the line if it stood inside it.

The status column does not prove that the words of a line are true, or which player of a game wrote them. It says only whether the line came from the game. The alert bar covers the column on its row, because only the client draws the alert bar.

Mouse capture is on, so the pane does its own selection. The terminal selection is still available with the modifier key of the terminal.

## Not tested

- A visual check in a terminal other than Rex. The spike measured the frames in code. Then the owner looked at the client in Rex. The image of the example `image-pane` showed, and it scrolled with the text. A copy by drag pasted the right text into another program. A live resize of the client with 3000 lines rewrapped the lines and kept the scroll position.
- Linux. All measurements come from one Apple M4 Max with a release build.
- Output from a game. The spike made its lines with a generator of MUD-like text.
- A wrap of all lines on more than one thread. The spike measured one thread only.

## Source

The spike of issue 3, merged in pull request 29. The code is `spikes/output-pane`. The command `cargo run --release -p output-pane -- bench` in `spikes/` gives the current measurements.
