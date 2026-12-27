---
name: link-urls
mode: short
status: adopted
recall: done
---
# Exploration: link-urls

## Problem

Question: How does the terminal client make each URL in a line a link that the terminal can open?

Why: The client captures the mouse and wraps a long URL over rows, so the terminal cannot find the URL alone (#646). The decision page for the terminal client names hyperlinks as a required feature.

If nothing is done: A player copies each URL by hand, and a wrapped URL needs a selection over rows.

- K1: The text of a game is not trusted. No byte of it can start, end or change an escape sequence.
- K2: The client finds the URL at the draw. No field goes into the API or into `crates/mu-model/src/edge.rs`.
- K3: The later Mac app uses the same client model, so the finder has no terminal code.
- K4: The change does not edit `crates/mu-server/src/images.rs`, because the change `world-id` works on it.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The terminals of the owner open an OSC 8 link with Cmd and a click while the client captures the mouse | The client would have to open links itself | tested | For Rex, the test of the owner in #646. For Ghostty, its source, read in this exploration | none: #646 holds the Rex test |
| A2 | A sequence of less than 2048 bytes passes each target terminal | A long link is lost | tested | Ghostty reads an OSC into a buffer of 2048 bytes. VTE and iTerm2 limit the URI to 2083 bytes, as the OSC 8 specification says | none: the design holds it |
| A3 | A cell of ratatui can hold a sequence in its symbol when its width is forced | The backend needs a field for links | tested | `CellDiffOption::ForcedWidth` in the pinned `ratatui-core/src/buffer/cell.rs`, and its branch in `diff.rs` compares the whole cell | none: the code holds it |
| A4 | A frame redraws only changed cells, so a sequence cannot open in one cell and close in a later one | A stale cell gets a wrong link or none | tested | `ratatui-core/src/buffer/diff.rs` gives changed cells only, and `TerminaBackend::draw` writes each symbol as it is | none: the code holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Does a plain click on a link open it? | No. Only the terminal opens a link, and the client starts no program | operator | no | yes | yes |
| C2 | Does a drawn picture carry the link of its URL? | Yes, with no underline and no link color | operator | no | yes | yes |
| C3 | Does a key open the last URL? | Not in this change. It gets an issue of its own | operator | no | yes | yes |
| C4 | Which schemes become a link? | `http` and `https` | agent | no | yes | yes |
| C5 | What is the limit of length? | A URL whose encoded form is over 1,900 bytes stays plain text, so the whole sequence stays under 2,048 bytes | agent | no | yes | yes |
| C6 | How does the client keep control characters out of the sequence? | The finder reads the text after `clean`, which shows a control character as U+FFFD. A URL with U+FFFD gets no link. The target is the form that the crate `url` writes, and it becomes a link only if each byte is from 33 to 126 | agent | no | no | no |
| C7 | Which lines get links? | Each line of an output pane and the unfinished line. No other text of the client | agent | no | yes | yes |
| C8 | How does a link look? | An underline and a color from a new part of the theme. A color that the game set stays | agent | no | yes | yes |
| C9 | Where is the finder? | In `mu-model`, with the crate `linkify` and the settings of the server. The sequence, the underline and the theme part are in the terminal code | agent | no | no | no |
| C10 | How does the sequence reach the terminal? | Each cell of a link holds a short mark with the id of the link in its symbol, so the diff sees a change of the link alone. The client puts its own backend around the one of termina. That backend writes the sequence with the URL around each run of cells of one link, and closes it at the end of the run. A mark with no known link writes nothing | agent | no | no | no |
| C11 | How do the rows of one link join? | An explicit `id` in each sequence, from the pane, the line, the start of the URL and a hash of the URL | agent | no | no | no |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The links live in the window of a pane and in the frame |
| adds | yes | `mu-model` gets `linkify` and `url`, which the workspace has. The OSC 8 output is a new pattern |
| hard | no | No stored data and no API holds a link, so a later change can replace each part |
| visible | yes | Each URL gets an underline and a color, and Cmd and a click opens it |
| breaks | no | The text, the copy and the selection of a line stay the same |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Find where a URL starts and ends in plain text | adopt | linkify crate, find URLs in text | https://docs.rs/linkify/latest/linkify/ | The server uses it with the same settings, so both agree. License MIT or Apache-2.0 |
| P2 | Write a link that survives a wrap and a partial redraw | borrow | OSC 8 hyperlinks in terminal emulators, ratatui OSC 8 hyperlink cell | https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda and https://github.com/ratatui/ratatui/issues/2854 | The specification asks a full screen program for an explicit `id`. The proposal for ratatui writes the sequence when the link changes from one cell to the next, and closes it at the end of a draw. It is not merged, so the client does the same in its own backend |

## Walkthrough

- The player starts `mu client` in Ghostty. The game sends `Bryn says, "See https://example.com/a/long/path"`. The URL has an underline and the color of links. The rest of the line does not change.
- The pane is narrow, so the URL covers two rows. Cmd and a click on either row opens the whole URL in the browser of the player.
- A plain click on the URL does what it does today, and a drag selects text. The copy of the line holds no sequence.
- The line of an image shows its picture. Cmd and a click on the picture opens its URL. The picture has no underline.
- A game sends its own OSC 8 sequence with a false target. The client drops it, and the text stays plain.
- A game sends a URL of 5,000 characters. It stays plain text.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A4, C10 | O1, O2 |
| old-data | Triggers. No data is stored | none |
| evidence | A1 against #646, A2 against the specification, A3 and A4 against the pinned source, C1 to C3 against the answers of the owner | none |
| cells | C1 to C11 | none |
| undecided | Walkthrough | none |
| unasked | C4 to C8 against #646 | none |
| prior-art | P1, P2 | none |
| contradiction | C6 against K1, C9 against K2 and K3 | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C10 | A game can fill the screen with long URLs. If each cell holds the whole URL, one frame needs tens of megabytes | fixed | C10 puts a short mark in the cell and the URL one time in a table of the frame | no |
| O2 | C10 | Two lines with different URLs show the same characters in the same cells after a scroll, so a diff of the characters alone leaves the old link | fixed | The mark in the symbol holds the id of the link, and C11 puts a hash of the URL into that id | no |

## Not yet specified

None.
