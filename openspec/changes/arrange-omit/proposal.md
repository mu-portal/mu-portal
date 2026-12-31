# Proposal

## Why

Arrange mode sets only what a pane shows. A player who adds a pane for one stream still gets its lines in `main`, and has to leave the mode and learn `/output-set`. Issue #746 tracks this change, in Phase 2, and the change closes it.

## What Changes

- Arrange mode gets the entry `arrange-omit`, which opens a text line for the `omit` of the picked output.
- The pane of a picked output shows its two lists of streams.
- While some stream shows in no pane, arrange mode has a row that names such streams.
- The entry `arrange-list-unshown`, or a click on that row, opens a box with each such stream and the reason.
- The last row of a picked output gets `; omits`, and `- hide` comes before `</> size`.

## Choices that the owner notices

- The default key of `arrange-omit` is `;`, and of `arrange-list-unshown` is `'`. No other key moves.
- The text line has the label `OMIT <block>`. An empty text leaves out nothing. `Tab` completes stream names, as on the line of `arrange-show`.
- The pane of a picked output shows `shows <patterns>`, and `omits <patterns>` if the list has a pattern. A line that is too wide ends with `…`. A pane with no room below the mark shows neither.
- The row is `No pane shows: <names> · ' list`. It shows the names that fit, then `+N`. The panes are one row shorter while it shows.
- A stream shows in the row only if the player sees its line in no pane. A page that `main` shows through the stream `main` does not count. A quiet stream does not count.
- The box has the title `not shown`, and one line for each stream with `<block> omits it` or `no pane shows it`. `Esc` closes it and the mode stays. The box changes nothing.
- With no stream to list, `'` shows `each stream shows in a pane` in the last row.
- The client keeps the last 256 pairs of a world and a set of streams for this list. An older one can leave the list.
- At 80 columns, the last row of a picked output no longer holds `</> size`. The keys still work, and a drag still resizes.

## Differences from the convention of the field

None.

## Not in this change

- No change of the layout file, the API, `mu layout output-set` or `/output-set`.
- No edit of a list from the box.
- No control in arrange mode for `quiet`, `worlds` or `group`.

## Documentation

The guide `guides/layouts.md` gets the two entries and the row. The command reference `guides/commands.md` gets the entries `arrange-omit` and `arrange-list-unshown`. The default keys of the client guide are written again. The glossary `glossary.md` gets one sentence about the row. The decision page `decisions/command-names.md` gets the two entries and the new verb. The dictionary of the commands in code gets the verb `omit`. The change gets one change note of the kind Added.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layout-editing`: arrange mode sets what a pane leaves out, and lists the streams that no pane shows.
- `client-overlay`: after a box of arrange mode closes, keys go to arrange mode again.
- `client-theme`: the row of the unshown streams and the rows `shows` and `omits` take parts of arrange mode.

## Impact

- `crates/mu-tui`: the arrange mode, its view and its box.
- `crates/mu-model`: the client keeps the sets of streams that it saw.
- `crates/mu-config`: two default keys and two entry names.
- No format of stored data and no API changes.
