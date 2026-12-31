# Proposal

## Why

A person who writes a long text cannot see its size, or how close it is to the size at which the client stops saving it. Today the only count is the status line segment `typed`, which is off by default, and the limit shows only as a warning after the text passes it. Issue [#1030](https://github.com/mu-portal/mu-portal/issues/1030) tracks the change.

## What Changes

- Each editor shows the counts of its own text on a divider line: the characters, the words, the lines, and the part of the 1 MiB draft limit that the text uses.
- A new client table `[editor-counts]` sets which counts show, their order, and how they are labeled.
- Two new theme parts style the readout.

Choices that a person notices:

- Place: the right end of the divider line below the editor. If no line is below, the readout takes the line above. An editor with neither line shows nothing. The readout takes no row from the text.
- When a shared line lies between two stacked editors, it belongs to the upper editor.
- The readout hides a join character of the lines where it covers one.
- The readout shows only while the editor holds text, and not in arrange mode.
- Characters are counted as the status line segment `typed` counts them. Words are runs of text between spaces and line breaks. Lines are the lines that the person broke, not the wrapped rows.
- The percent is rounded down, and reads `<1%` below 1.
- A count of one is singular: `1 line`.
- Above 1,048,576 bytes the readout takes the warning color and reads `over 1 MiB, not saved` in place of the percent. Even with the percent turned off, it does so. The warning notice stays as it is.
- In a narrow editor the lines go first, then the words, then the percent. Above the limit the warning stays longest. If nothing fits, the line stays plain.
- Defaults: `show = ["chars", "words", "lines", "limit"]` and `labels = "words"`. `show = []` turns the readout off. `labels` is `words`, `letters` or `none`, one value for all counts.
- Refusals: an unknown name, a name twice, or a value of the wrong type makes the client layer bad, as for `[statusline]`.
- Theme parts `editor-count` and `editor-count-over`. With no theme setting they give the color of the divider line and the warning color.
- Untested: the time that the counting takes on a large text.

Where this differs from the usual tool: many editors show counts in a status line, and this client shows them on each editor's own divider line. A character is a code point, as in `typed`, and not a grapheme.

Not in this change:

- The 65,536 byte limit of the input history. It does not stop a send.
- A separate count of the part of the limit that is left. The percent used of 1 MiB gives it.
- A setting for one editor of a layout.
- A setting for the readout in arrange mode, and a command that changes these settings.
- Any change to the draft limit or to the `typed` segment.

## Capabilities

### New Capabilities

- `editor-counts`: the readout of the text of an editor, its place, its forms and the table `[editor-counts]`.

### Modified Capabilities

- `client-theme`: two new theme parts and their built-in styles.
- `client-config`: a client layer can hold the table `[editor-counts]`.
- `client-layout`: the readout covers the cells of a rule that it takes, also a joined box character.
- `config-store`: `mu config show` prints the defaults of `editor-counts` for a server that does not send the table.

## Impact

- `crates/mu-config`: the client layer gets the table `[editor-counts]` and the theme gets two parts.
- `crates/mu-proto`, `crates/mu-server`, `crates/mu-model` and `crates/mu-cli`: the configuration reply carries the table, and `mu config show` prints it.
- `crates/mu-tui`: the view draws the readout on the divider lines.
- Docs: the page `guides/client.md`, and the glossary, which gets the concept of the editor counts. No command, verb or noun of the command dictionary changes, so the command reference and the page Command names stay.
- A change note.
