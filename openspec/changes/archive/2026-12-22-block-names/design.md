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

`Change::Rename` in `mu-config` does these steps in order. It stops with no change if the new id is the old id. It writes `show` for an output with no `show` whose name the player chose, with the default streams of the old id. It moves the table: a block with a table (also one that the step before made) replaces a leftover of the new id, and a block with none takes the leftover. It sets the id on the line and in each anchor, in the order of the lines. It then builds the layout with the rules of every other change, so those rules refuse a bad result.

One function of `table.rs` gives the default streams of an id, and `OutputTable::takes` and the rename both use it. One place in `mu-config` holds the form of an id that mu gave (`main-` and a number from 2): the generator that `addable` of arrange mode calls, and its test. `Changed` says whether a leftover table was taken or replaced, and one function beside `REWRITTEN` gives the text of that notice to every caller.

Alternative: a hide and a place. Rejected: a hide refuses an anchor or writes the whole plan again.

Enforced by tests in `mu-config`.

### D2: The save carries the renames, and the server keeps them in memory

`SaveLayoutRequest` gets `repeated Rename renames`, and `EditLayoutRequest` gets the change `rename`. `EditLayoutResponse` gets the outcome of the leftover table. The server keeps a step for every save and edit of a layout, also one with no rename, so the versions join up: the name of the layout that the save started from, the version before (empty for a built-in layout), the version after and the renames. It keeps the last 32 steps of each layout name, in memory. `NamedLayout` and `GetClientConfigResponse` carry the steps.

A client walks back from the new version, newest step first, to the version that it holds, and applies the renames of those steps in order. A step with an empty version before applies only to a client that shows the layout that the save started from. With no path, it applies none.

The client sends the net renames of a session: a chain becomes one pair, and a swap keeps its temporary name. A plan has at most 32 lines, so this is at most 48 pairs. The server refuses more than 64. The renames are a hint about panes, so the server does not check them against the plan.

Alternatives: each client compares the old and the new layout (rejected by the owner: two renames in one save cannot be told apart); a field in the layout file (rejected: a new stored format for a passing fact).

Enforced by tests in `mu-server`, `mu-model` and `mu-cli`.

### D3: A rename swaps the panes of two ids

The client core swaps the keys of the panes of the old and the new id, tabs too, for each owner whose layout is the renamed one. It swaps the key and the value of the front of each stack (`fronts`) in the same way. A change of the layout that is only renames keeps the tabs: the core tells it apart from another new layout id by the renames that come with it. A swap keeps each `PaneId`, so scroll and selection stay, it loses nothing when the new id already has a pane, and the same swap takes it back. Each place that puts another layout on the screen passes the renames between the two: a command, a step of arrange mode, its undo and cancel, a failed save and a new configuration. The listener gives the surface the pairs of pane keys that it swapped, and `mu-tui` moves the text of an editor and the input focus with them.

The key of the pane of an output with `worlds` holds the list and the id, and no layout. So layouts with the same id and list share one pane, and a rename in one layout meets a pane of several. One rule decides: the pane moves with the rename, unless another layout in use already has the new id with that list and the pane of the new id holds a line. Then the block joins that pane and nothing swaps. A rename that the server does not have yet keeps a record of whether it swapped, so taking it back undoes the same. The core keeps, for each owner, the version of each layout that its panes followed, so a world that was away still takes the renames when it comes back.

Alternative: copy the lines. Rejected: two copies of a line, and an undo that must remove one.

Enforced by tests in `mu-model` and `mu-tui`.

### D4: Arrange mode gets a text line and keeps a new pick

The state of arrange mode gets an optional text line with its kind (name, show, layout name) and an `EditorState`. While it is open, a key that types a character is text. The editor entries of `[keys]` run on the line: the actions of `update.rs` take the editor that they change, so no second dispatch of those entries exists. A key with no character that the arrange context binds to `arrange-save` or `arrange-cancel` saves or closes. An accepted name or `show` is one `Change`, and so one step of the undo list.

A place of a new block turns the pick of a new block into a pick of the shown block. A rename moves the pick to the new id. The last row takes the name of the layout from the model.

Enforced by tests in `mu-tui`.

### D5: The client keeps the names of the streams that it saw

The core keeps at most 64 stream names of the lines that it takes, newest seen kept, with no internal stream, and the snapshot gives them. They are lost when the client stops, and the lines loaded from the journal fill them again. Tab ranks the last pattern of the text against them with `mu_model::rank::rank_words`.

Alternative: a call that gives the streams of the line rules. Rejected by the owner: it needs a new call, and a rule with a template still gives only a pattern.

Enforced by a test in `mu-model`.

### D6: The entries and keys

New arrange entries `arrange-rename` (`,`), `arrange-show` (`.`) and `arrange-save-as` (`w`). When the line of `arrange-save-as` opens, the client asks the server for the names of the layouts, and the line refuses a taken one, because a refused save drops each change of the mode. `arrange-save` gets Ctrl+S, and Enter has no binding in the arrange context. An Enter with no binding sets the message of the last row. The dictionary gets the verb `rename`. The entry and the command are `block-rename`. The verb of `mu layout` has the same name. The last row drops its parts in the order that the spec states.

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
| The last row names the layout | D4, D6 |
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
| A renamed block joins a shared pane | D3 |
| An arrange keymap with no key to leave the mode is refused | D6 |
| The server passes the renames of a save | D2 |
| mu layout block-rename renames a block | D1, D2 |
| The default marks skip the movement letters | D6 |
| The last row of arrange mode names the state and its keys | D6 |
| The last row shows the undo, the list of blocks and a refused change | D6 |
| The last row of arrange mode fits the screen | D6 |
| The marks and the last row show the keys of the arrange keymap | D6 |
| A wheel step names a mark or a part that has no key | D6 |
| A new layout with a taken name waits for a confirmation | D6 |
| The keys of an entry come from the keymaps in use | D6 |
| The default sequences of the panes | D6 |
| A tab lasts until the layout on the screen changes | D3 |

## Reuse

- The rename change follows `Layout::hide` and `Change` in `crates/mu-config/src/layout/change.rs`.
- The leftover and table rules use `crates/mu-config/src/layout/table.rs`.
- The pane swap is in `Panes` of `crates/mu-model/src/state/lines.rs` and follows its map of keys.
- The command follows the command `block-hide` in `crates/mu-model/src/commands.rs` and `crates/mu-model/src/layouts.rs`.
- The verb follows `BlockHide` in `crates/mu-cli/src/layout_verb.rs`.
- The API follows `SaveLayout` in `crates/mu-proto/proto/mu/v1/portal.proto` and `save_layout` in `crates/mu-server/src/store.rs`.
- The text line holds an editor of `crates/mu-tui/src/editor.rs` and takes its keys as the editors of `crates/mu-tui/src/model/editors.rs` do, through the actions of `crates/mu-tui/src/update.rs`.
- The Tab completion uses `rank_words` of `crates/mu-model/src/rank.rs`.
- The default streams of an id and the new ids of arrange mode move to `crates/mu-config/src/layout/table.rs` and `crates/mu-config/src/layout/change.rs`, from `crates/mu-tui/src/arrange.rs`.
- The entries follow `crates/mu-tui/src/registry.rs` and `crates/mu-config/src/entries.rs`.

## Invariants

- I1: A rename keeps the shape of the screen. Enforced: `crates/mu-config/src/layout/change.rs`. Test: a property test in `crates/mu-config` that renames a block of a generated layout and compares the solved panes.
- I2: A rename and then its reverse gives each pane its lines again. Enforced: `crates/mu-model/src/state/lines.rs`. Test: `a_rename_and_back_keeps_each_line` in `crates/mu-model/tests/layout_edit.rs`.
- I3: A client applies each rename of a step one time. Enforced: `crates/mu-model/src/state/renames.rs`. Test: `an_own_rename_is_not_applied_twice` in `crates/mu-model/tests/layout_writes.rs`.
- I4: While a text line is open, no key runs a step of arrange mode but save and cancel. Enforced: `crates/mu-tui/src/arrange.rs`. Test: `letters_are_text_in_the_name_line` in `crates/mu-tui/tests/arrange.rs`.

## Not covered

- `w` with a name that another client takes after the line opened, or with Enter before the names arrive, ends the mode. The server then refuses it and the screen goes back to the layout of before the mode, so the player arranges again.
- A click or a drag while a text line is open has no tested behavior.
- A pane of an output with `worlds` is shared by the layouts that have its id and list. A rename in one of them moves its lines, also for a world whose layout keeps the old id. When a block joins a pane, the lines under its old name do not come along. They stay in the journal.
- Two layouts that share two panes and exchange the names of the two: the lines can end under a name that no layout shows. An output with no `worlds` that has the id of a shared pane of another layout can move that pane when it is renamed.
- A layout file that a person edits by hand: no renames, so no lines move.
- A stream that no line of this client carried is not in the list of the `.` line.
- The renames are not checked against the plan of the save. A caller that sends a false pair swaps two panes of the clients, and no stored data changes.
