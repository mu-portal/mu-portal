# Design

## Context

Arrange mode holds its state in `Arrange`, in `crates/mu-tui/src/arrange.rs`. Its text line has the kinds `Name`, `Show` and `SaveAs`. `crates/mu-tui/src/arrange_view.rs` computes each element of the mode, and the draw code and the mouse code both read it. `solved_now` gives the mode one row less than the screen, for the last row. The core keeps the last 64 stream names, but not which names one line had. `Layout::unshown` gives the streams that the warning of a line names.

## Goals / Non-Goals

**Goals:**

- The list of unshown streams and the warning use the same function, so they agree.
- The draw code and the mouse code read one value for the new row and the new rows of a pane.

**Non-Goals:**

- A change of where a line goes, or of the warning.
- A new field of the API or of a file.

## Decisions

### D1: Two arrange entries

`arrange-omit` (`ArrangeAct::Omit`) and `arrange-list-unshown` (`ArrangeAct::ListUnshown`) go into the registry, `crates/mu-config/src/entries.rs` and `[keys.arrange]` with `;` and `'`. The dictionary gets the verb `omit`. Alternative: one key that steps through the fields of an output. That hides `omit` behind `show`.

### D2: The omit line is a kind of the text line

`LineKind::Omit` reuses `TextLine`, its completion and its accept. It reads the text with `Patterns::read`, as `Show` does, and sets `TableChange::omit`. An empty list empties the field. `Show` and `Omit` share one helper of the accept, which takes the `TableChange` to apply.

### D3: The core keeps the sets of streams

`SeenStreams` also keeps the last 256 pairs of a world and a set of streams, without internal streams, and the one seen last goes to the back. One function of `streams.rs` puts an item at the back of a `VecDeque` with a limit: it moves an item that is there, and else drops the oldest at the limit. The names use it with 64 and the sets with 256. The core gives the sets of the current world through a method that takes `&self`. Alternative: the entries of `Sight`. They also hold read positions and kinds of events, and their limit is for each world.

### D4: The layout computes the list

One method of `Layout` gives the missing streams of a line: none if `showing` finds an output, and else `unshown`. `route` in `crates/mu-model/src/state.rs` and the list both call it. A second function of `Layout` takes the name of the current world and the seen sets, and collects the missing streams of each set. A pattern of an `omit` with no `*` and no `?`, of an output that admits the world, adds a set of one name, if `StreamName::new` takes it, it is no internal stream, and no seen set holds it. The function gives each name one time, in the order of the alphabet, with the first output of the plan that admits the world and whose `omit` matches it. A native app can use the same function.

### D5: Arrange mode holds the list of this moment

`Arrange` keeps the result of D4. The model computes it again at the start of the mode, after each change of the layout on the screen, and at the end of each update, so a line of a game can add a name. `solved_now`, the overlay and the key of the box read this value. While it is not empty, `solved_now` takes two rows from the screen in place of one. Alternative: a row drawn over a pane. It can hide a pane of one row.

### D6: The box is one more content of a modal

A `Content` of `crates/mu-tui/src/modal.rs` holds the unshown streams, and the box lays out its lines for its width. `follow_unshown` gives an open box each new list, and it closes a box with nothing left to list. The box scrolls as the other contents do, and it uses the modal key context. While it is open in arrange mode, keys and the mouse go to the modal and not to the mode. The mode ends on several paths: `end_edit`, `follow_edit` after a new configuration or a failed save, and `follow_focus` after a change of the current world. Each path runs `Model::sync`, so the end of `sync` closes the box if arrange mode is off. A screen that is too small closes each modal already.

### D7: The order of the last row

The parts of a picked output are move, `mark onto`, name, shows, omits, hide, size, drop. The fit keeps its rule, so `size` is the part that goes at 80 columns.

### D8: The rows of the picked pane

The overlay of the pane of a picked output holds the rows `shows …` and `omits …`, below the mark and inside the frame. A function of `OutputTable` gives the patterns that the output shows, with the default streams. `describe` in `crates/mu-config/src/layout/solve.rs` uses it too. `PaneView::covers` holds the cells of the two rows, so they do not take `arrange-content`. A wide row is cut with `Profile::cut` and `text_row::ELLIPSIS`, with no new cut in `arrange_view.rs`.

## Risks / Trade-offs

- [The panes get one row shorter when a line of a game adds the first name] → Only arrange mode does it, and the player dims the text there already.
- [The list reads each seen set against each output at the end of each update] → At most 256 sets and 8 outputs, and only in arrange mode.
- [`'` or `;` clashes with a binding that a player made] → The layer of the player wins, as for each default key.

## Requirement map

| Requirement | Decision |
|---|---|
| Arrange mode sets what a pane leaves out | D1, D2 |
| The picked output shows its stream lists | D8 |
| Arrange mode names the streams that no pane shows | D5 |
| A stream is unshown if no pane shows its line | D3, D4 |
| A box lists the unshown streams | D1, D6 |
| The show line lists the streams that the client saw | D2 |
| The default keys of arrange mode | D1 |
| The last row of arrange mode names the state and its keys | D7 |
| The last row of arrange mode fits the screen | D7 |
| Arrange mode has its own key context | D6 |
| A placed new block stays picked | D1 |
| The modal closes before the alert bar | D6 |

## Reuse

- The omit line: `LineKind::Show` in `crates/mu-tui/src/arrange.rs`.
- The seen sets: `SeenStreams` in `crates/mu-model/src/state/streams.rs`.
- The list: `Layout::unshown` in `crates/mu-config/src/layout/mod.rs`.
- The box: the contents of `crates/mu-tui/src/modal.rs`.
- The new row and the pane rows: the overlay of `crates/mu-tui/src/arrange_view.rs`.
- The cut of a wide row: `Profile::cut` in `crates/mu-tui/src/width.rs` and `ELLIPSIS` in `crates/mu-tui/src/text_row.rs`.
- The one rule of a missing stream: `route` in `crates/mu-model/src/state.rs`.

## Invariants

- I1: A quiet stream is never listed. Enforced: `crates/mu-config/src/layout/mod.rs`. Test: `a_quiet_stream_is_not_unshown`.
- I2: A set of streams that an output shows gives no name. Enforced: `crates/mu-config/src/layout/mod.rs`. Test: `a_shown_line_gives_no_unshown_stream`.
- I3: The core holds at most 256 seen sets. Enforced: `crates/mu-model/src/state/streams.rs`. Test: `the_oldest_set_of_streams_goes`.
- I4: The box never changes the layout. Enforced: `crates/mu-tui/src/modal.rs`. Test: `the_box_of_unshown_streams_changes_nothing`.
- I5: No key reaches an editor in arrange mode, also with the box open. Enforced: `crates/mu-tui/src/update.rs`. Test: `no_key_under_the_box_reaches_the_editor`.
- I6: The box is never open while arrange mode is off. Enforced: `crates/mu-tui/src/model.rs`. Test: `the_end_of_the_mode_closes_the_box`.
- I7: The row of unshown streams fits the screen, and its names and `+N` count the whole list. Enforced: `crates/mu-tui/src/arrange_view.rs`. Test: `the_row_of_unshown_streams_fits_each_width`.
- I8: A pattern that is no stream name, or an internal one, is never listed. Enforced: `crates/mu-config/src/layout/mod.rs`. Test: `a_pattern_that_is_no_stream_name_adds_nothing`.

## Not covered

- A stream of a line that the client never got, such as a line older than what it loaded.
- A name too long for the row. The row then holds only `+N`.
- A screen so small that one row less leaves a pane no room. The solver treats it as any small screen.
- A new line that comes during a drag of a border can add the row and move the border.
