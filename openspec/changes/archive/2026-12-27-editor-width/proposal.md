# Proposal

## Why

An editor that stands beside another block cannot get a width. The two editors of a layout share the row in halves, and no sentence, key or drag changes that. The owner sees an editor as a pane with another kind of block, so its width needs the same controls as the width of each other pane.

Issue #908 tracks this change, in Phase 2. The change also closes #836, #910 and #911, because they are in the same code and in the same requirements.

## What Changes

- An editor left or right of its anchor, or at the left or the right edge, takes a width: a percent or a count of columns. A sentence can give it a width and a `max` together, such as `editor as scratch right of editor, 37%, max 3`.
- A drag of the rule beside such an editor, `>` and `<` in arrange mode, `/block-size` and `mu layout block-size` set that width.
- An editor whose line gives a width keeps at least 10 columns while the terminal has room.
- The spec states which panes give rows to an editor that grows (#836). The solver does not change for this. The guide shows the layout in which a side column keeps its rows.
- `/block-size <block> fill` for the block of the first line shows a notice (#910).
- The requirement on the tables of a layout names the field `group` (#911).
- **BREAKING** for contributors, not for a user of `mu`: the requirement about the text of the layout guide goes away. The project writes no requirement about the text of a page, and a review covers the guide.

## Choices that the owner notices

- The width comes first and `max` comes second. The other order is a bad sentence, and the error says so.
- An editor above or below its anchor, or at the top or the bottom edge, still takes only `max`. Its text decides its rows. The error says where an editor takes a width.
- `/block-size` takes one size at a time. A new width keeps the `max`, and a new `max` keeps the width. A drag and the keys of arrange mode keep the `max` too.
- `fill` clears the width and the `max`. Today it already clears the `max`.
- A move in arrange mode writes the line with no size, as today for each block. So an editor that moves loses its width and its `max`.
- A drag and the keys keep 10 columns on both sides of the rule, as for two outputs. An editor whose line gives no width can still get narrower than that, as today.
- The left one of two editors has no width of its own if its line places it below `main`. The pick of that editor and `>` still say `takes no size`, as for `main` beside an output.
- The rule between two editors, or between an output and an editor, now follows a drag. Before, a drag there did nothing if only an editor could carry the size.
- An editor stops before the rows of its text if a pane with a size above it leaves too few rows, as today.
- An output with no size gives up the rule between it and an editor that a line places after it, as it does beside another output. With `output as side left of main` and `editor left of main`, the key `>` then resizes the editor, and says `takes no size` for `side`. `/block-size side 30%` still works, and gives the rule back to `side`.
- The notice for a size of the first block names only blocks that can take a size. For the layout `default` it named `tabs` and `editor`, which take none.
- An editor in a row that is as wide as the screen still takes rows from each column above it. That is the layout of #836, and the answer is another order of the lines.

Not tested: a layout with an editor width in an older build. That build refuses the layout and says so, and the project supports no downgrade.

## Differences from the convention of the field

None. A pane with typed text has a width as each other pane.

## Not in this change

- What a pane leaves out in arrange mode. Issue #746 holds it.
- A height for an editor, or a smallest count of rows.
- Columns of two rows of panes that line up and then act as one column.
- A size that stays with a block after a move.

## Documentation

Two pages change: the guide of the layouts (sizes, several editors, the commands) and the decision page of the layout model. The help text of `block-size` names each form of a size already, so the command reference stays. No command, no verb and no word of the dictionary is new. The change gets change notes of the kinds Added and Fixed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-layout`: the width of an editor, the smallest width, the panes that give rows to an editor, the fields of a table, and one requirement less.
- `layout-editing`: the controls of the width of an editor, and `/block-size` for the block of the first line.

## Impact

The layout code of `mu-config` (reader, tree, writer, solver, changes) and the tests of `mu-config`, `mu-tui` and `mu-cli`. The API carries a line and a size as text, so `portal.proto` does not change. No new dependency. A layout file that loads today gives the same screen.
