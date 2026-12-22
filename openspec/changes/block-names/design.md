# Design

## Context

See proposal.md. Three facts shape the design:

- A pane of lines has a `PaneKey` of owner, block id and tab, so a new id is a new, empty pane.
- The client saves a whole layout with `SaveLayout`, one time for a session of arrange mode. The other clients get only the new layout, which does not say which name became which.
- The client has no list of the line rules. Each line carries the names of its streams.

## Goals / Non-Goals

**Goals:** one rename rule for the client, `mu layout` and arrange mode; lines that follow a rename on every client; no change of a stored format.

**Non-Goals:** a rename of a layout, of a stream or of a line rule; a list of the streams of the server.

## Decisions

### D1: The rename is one change of the layout

`Change::Rename` in `mu-config` sets the id on the line, replaces it in each anchor and moves the table, in the order of the lines. It writes `show` for a name that the player chose (`main` gets `main` and `notices`), and applies the leftover rule. An id is a name that mu gave if the block is an output and the id is `main-` and a number from 2. The change then builds the layout with the rules of every other change, so those rules refuse a bad result. `Changed` says whether a leftover table was taken or replaced, and the caller turns that into the notice.

Alternative: a hide and a place. Rejected: a hide refuses an anchor or writes the whole plan again.

Enforced by tests in `mu-config`.

### D2: The save carries the renames, and the server keeps them in memory

`SaveLayoutRequest` gets `repeated Rename renames`, and `EditLayoutRequest` gets the change `rename`. For each save with renames the server keeps a step: the version before (empty for a built-in layout), the version after and the renames. It keeps the last 32 steps of each layout name, in memory. `NamedLayout` and `GetClientConfigResponse` carry the steps. A client walks back from the new version, newest step first, to the version that it holds, and applies the renames of those steps in order. With no path, it applies none.

The renames are a hint about panes, not about stored data, so the server does not check them against the plan.

Alternatives: each client compares the old and the new layout (rejected by the owner: two renames in one save cannot be told apart); a field in the layout file (rejected: a new stored format for a passing fact).

Enforced by tests in `mu-server`, `mu-model` and `mu-cli`.

### D3: A rename swaps the panes of two ids

The client core swaps the keys of the panes of the old and the new id, tabs too, for each owner whose layout is the renamed one. A swap keeps each `PaneId`, so scroll and selection stay, it loses nothing when the new id already has a pane, and the same swap takes it back. Each place that puts another layout on the screen passes the renames between the two: a command, a step of arrange mode, its undo and cancel, a failed save and a new configuration. The listener gives the renames to the surface, and `mu-tui` moves the text of an editor and the input focus with them.

Alternative: copy the lines. Rejected: two copies of a line, and an undo that must remove one.

Enforced by tests in `mu-model` and `mu-tui`.

### D4: A text line of arrange mode is one editor of one row

The state of arrange mode gets an optional text line with its kind (name, show, layout name) and an `EditorState`, as the search view does. While it is open, its keys are those of `[keys]`, and only `arrange-save` and `arrange-cancel` come from `[keys.arrange]`. An accepted name or `show` is one `Change`, and so one step of the undo list.

Enforced by tests in `mu-tui`.

### D5: The client keeps the names of the streams that it saw

The core keeps at most 64 stream names of the lines that it takes, newest seen kept, with no internal stream, and the snapshot gives them. They are lost when the client stops, and the lines loaded from the journal fill them again.

Alternative: a call that gives the streams of the line rules. Rejected by the owner: it needs a new call, and a rule with a template still gives only a pattern.

Enforced by a test in `mu-model`.

### D6: The entries and keys

New arrange entries `arrange-rename` (`,`), `arrange-show` (`.`) and `arrange-save-as` (`w`). `arrange-save` gets Ctrl+S, and Enter has no binding in the arrange context. An Enter with no binding sets the message of the last row. The dictionary gets the verb `rename`. The entry and the command are `block-rename`. The verb of `mu layout` has the same name.

Enforced by the tests of the dictionary and of the default keys, and by the tests of the arrange spec.

## Risks / Trade-offs

- A player presses Enter to save → the last row says which key saves, and a change note says it.
- A terminal that keeps Ctrl+S for flow control → the client runs the terminal in raw mode; task 4.1 makes sure that the key arrives.
- A client that misses more than 32 saves, or a server restart, loses the hint → the pane shows no lines until the client starts again, and no line is lost in the journal.
- An older client ignores the new fields of the API and shows the renamed pane empty.

## Migration Plan

No stored format changes, so no migration step. A layer that binds Enter to `arrange-save` keeps that binding. A rollback of the build keeps every layout file good.

## Telemetry

No new entry point, exit point or seam: the renames travel in the calls `SaveLayout`, `EditLayout` and `GetClientConfig`, which have their spans.

## Requirement map

| Requirement | Decision |
|---|---|
| The block-rename command renames a block | D1, D6 |
| A rename keeps what a pane shows | D1 |
| A rename onto a leftover table says which table stays | D1 |
| A bad or taken name renames nothing | D1 |
| Arrange mode renames the picked block | D4, D6 |
| Arrange mode sets what a pane shows | D4 |
| The show line lists the streams that the client saw | D5 |
| The text line of arrange mode takes the text keys | D4 |
| A placed new block stays picked | D4 |
| The last row names the layout | D4 |
| Arrange mode saves the layout under a new name | D4, D6 |
| The save key saves and Esc restores | D6 |
| A border can move in arrange mode | D6 |
| A change keeps the other lines of the plan | D6 |
| Arrange mode marks each block | D6 |
| Each finished change saves the layout | D6 |
| The default keys of arrange mode | D6 |
| The start of arrange mode ends a drag of a border | D6 |
| A renamed block keeps its lines | D3 |
| Other clients follow a rename | D2, D3 |
| An arrange keymap with no key to leave the mode is refused | D6 |
| The server passes the renames of a save | D2 |
| mu layout block-rename renames a block | D1, D2 |

## Reuse

- The rename change follows `Layout::hide` and `Change` in `crates/mu-config/src/layout/change.rs`.
- The leftover and table rules use `crates/mu-config/src/layout/table.rs`.
- The pane swap is in `Panes` of `crates/mu-model/src/state/lines.rs` and follows its map of keys.
- The command follows the command `block-hide` in `crates/mu-model/src/commands.rs` and `crates/mu-model/src/layouts.rs`.
- The verb follows `BlockHide` in `crates/mu-cli/src/layout_verb.rs`.
- The API follows `SaveLayout` in `crates/mu-proto/proto/mu/v1/portal.proto` and `save_layout` in `crates/mu-server/src/store.rs`.
- The text line uses `crates/mu-tui/src/editor.rs`, as `crates/mu-tui/src/search_view.rs` does.
- The entries follow `crates/mu-tui/src/registry.rs` and `crates/mu-config/src/entries.rs`.

## Invariants

- I1: A rename keeps the shape of the screen. Enforced: `crates/mu-config/src/layout/change.rs`. Test: a property test in `crates/mu-config` that renames a block of a generated layout and compares the solved panes.
- I2: A rename and then its reverse gives each pane its lines again. Enforced: `crates/mu-model/src/state/lines.rs`. Test: `a_rename_and_back_keeps_each_line` in `crates/mu-model/tests/layout_edit.rs`.
- I3: A client applies each rename of a step one time. Enforced: `crates/mu-model/src/layouts.rs`. Test: `an_own_rename_is_not_applied_twice` in `crates/mu-model/tests/layout_writes.rs`.
- I4: While a text line is open, no key runs a step of arrange mode but save and cancel. Enforced: `crates/mu-tui/src/arrange.rs`. Test: `letters_are_text_in_the_name_line` in `crates/mu-tui/tests/arrange.rs`.

## Not covered

- A pane of an output with `worlds` is shared by the layouts that have its id and list. A rename in one of them moves its lines, also for a world whose layout keeps the old id.
- A layout file that a person edits by hand: no renames, so no lines move.
- A stream that no line of this client carried is not in the list of the `.` line.
- The renames are not checked against the plan of the save. A caller that sends a false pair swaps two panes of the clients, and no stored data changes.
