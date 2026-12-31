# Design

## Context

See `proposal.md` for the motivation. A client gets its configuration from the server. `mu-config` reads and checks the client layers, the server sends the result in `GetClientConfigResponse`, and `mu-model` holds it for a surface. `mu-tui` draws the divider lines first and then each pane. An editor pane has no frame and no title row. Each two panes have one divider line between them.

The draft limit is `DRAFT_MAX` of `mu-model`, in bytes of the text of one editor.

## Goals / Non-Goals

**Goals:**

- The readout is drawn on cells that a divider line already takes, so no pane changes its size.
- The counts of a text are made once for each change of the text, not once for each draw.

**Non-Goals:**

- A readout in a client other than the terminal client.
- A new rule for the draft limit.

## Decisions

### D1: The table is a table of a client layer

`[editor-counts]` holds `show` and `labels`, as `[time-dividers]` holds its two fields. Each field is optional in a layer, so a later layer keeps what it does not set. The names of the counts and of the label forms are checked as the segments of the statusline are, so a bad value makes the layer bad with the path of the field. `editor-counts.show` and `editor-counts.labels` join `FIELD_PATHS`.

Alternative: fields of the editor line of a layout. It would set one editor apart from another, which nobody asked for, and it changes the layout language.

### D2: The configuration reply gets one message

`GetClientConfigResponse` gets the message `EditorCounts` with `repeated string show` and `string labels`. The message can be absent. A client that gets no message keeps its defaults, so an empty `show` in a message means "off" and never "not sent". A new field of a reply breaks no older reader.

### D3: The text of the readout is a module of its own

A new module of `mu-tui` counts a text and builds the readout for a width. It takes the lines of an editor and gives the counts: code points with the line breaks, runs between white space, lines, and bytes. The bytes include one for each line break, as the text that the client saves does. The editor state keeps the counts and drops them at each edit and at each new text.

The module builds the list of parts in the order of `show`. With more bytes than `DRAFT_MAX`, the limit part becomes the warning, and the warning is added at the end if `show` has no `limit`. It then leaves out parts in a fixed order until the text, two blank cells and one cell of the line fit in the columns of the editor. The widths come from the width profile of the terminal.

Alternative: count in the draw. A text near 1 MiB would be read at each draw.

### D4: One draw step puts the readout on the lines

A draw step runs after the panes. It does nothing in arrange mode. For each editor pane with text, it takes the row below the pane if a divider of the solved layout holds that row. Otherwise it takes the row above, if a divider holds it and no editor pane ends there in a column of this pane. The second condition gives a shared line to the upper editor, also while the upper editor is empty.

Alternative: draw in the draw function of the editor. That function sees one pane, and the line lies outside the pane.

### D5: Two theme parts add to the style under them

`editor-count` adds its fields to the style that the line cell has, so with no field set the readout looks like the line, also while the line is lit under the mouse. Above the limit, the step patches the cell with the style of `notice-warning` and then adds `editor-count-over`. Neither part has a built-in field or a leader.

Alternative: built-in colors for both parts. A theme that changes `rule` or `notice-warning` would then not reach the readout.

## Risks / Trade-offs

- [A line of a moved layout holds a joint inside the cells of the readout] → The readout covers the joint. The line stays readable beside it.
- [Existing snapshots and tests expect a plain line below an editor with text] → The task of the draw updates them, and each update is read.
- [A drag starts on a cell of the readout] → The drag reads the place of the line, not the character on it.

## Migration Plan

The change adds an optional table to the client layers and an optional message to the reply. No stored data changes its format, so no migration is needed. No new entry point or seam, so no new span or metric is needed. No planned part of the target architecture is built, so no diagram changes.

## Requirement map

| Requirement | Decision |
|---|---|
| An editor shows the counts of its text | D3, D4 |
| The readout sits on a divider line | D4 |
| A shared line belongs to the upper editor | D4 |
| Each count has one meaning | D3 |
| The limit count is a percent of the draft limit | D3 |
| A text above the limit shows that it is not saved | D3, D5 |
| A narrow editor shortens the readout | D3 |
| Arrange mode hides the readout | D4 |
| The field show picks the counts | D1, D2 |
| The field labels sets the words of the counts | D1, D3 |
| A layer sets each field of the counts | D1 |
| A bad table of counts makes its layer bad | D1 |
| The editor counts have a style | D5 |
| The counts above the limit have a style | D5 |

## Reuse

- The table and its merge: `TimeDividersTable` in `crates/mu-config/src/layer.rs`.
- The check of the names: `Segment::check` in `crates/mu-config/src/label.rs`.
- The theme parts: `Part` in `crates/mu-config/src/theme.rs`.
- The message of the reply: `TimeDividers` in `crates/mu-proto/proto/mu/v1/portal.proto`, filled in `crates/mu-server/src/service.rs`, read in `crates/mu-model/src/configure.rs` and printed in `crates/mu-cli/src/config_verb.rs`.
- The counts module: `crates/mu-tui/src/editor_counts.rs` (new), shaped as `crates/mu-tui/src/time_divider.rs`, which builds the text of a row apart from its draw.
- The draw step: `draw_scroll_title` in `crates/mu-tui/src/view.rs`.
- The tests: `crates/mu-tui/tests/editor_counts.rs` (new), with the helpers of `crates/mu-tui/tests/time_divider.rs`.

## Invariants

- I1: The readout changes no cell of a pane, only cells of a divider line. Enforced: `crates/mu-tui/src/view.rs`. Test: `default_readout`.
- I2: The readout stays inside the columns of its editor. Enforced: `crates/mu-tui/src/editor_counts.rs` (new). Test: `two_editors_side_by_side`.
- I3: The characters count of a text is the count of the statusline segment `typed` for that text. Enforced: `crates/mu-tui/src/editor_counts.rs` (new). Test: `chars_match_the_typed_segment`.
- I4: The counts are of the text that the editor holds now, also after a walk through the input history or a pulled draft. Enforced: `crates/mu-tui/src/editor.rs`. Test: `counts_follow_a_new_text`.

## Not covered

- The time to count a text near 1 MiB after each edit. It is not measured.
- Words of a script that writes no spaces. A run of such text is one word.
- A joint of divider lines inside the cells of the readout. The readout covers it.
- An editor whose line above lies only in part below another editor. It shows no readout there, though part of the line is free.
- A terminal that draws `·` in another width than its width profile says.
