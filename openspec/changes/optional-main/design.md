# Design

## Context

See proposal.md for the reason. The record `explore.md` holds the facts and the choices C1 to C6, and clarify.md holds the answers of the owner.

Today one check refuses a layout with no `main`: the function `check` in `crates/mu-config/src/layout/table.rs`. The server and the client both use it, and each change of the layout goes through it, from a command, the mouse and arrange mode. The hide operation in `crates/mu-config/src/layout/change.rs` refuses only the last block of a kind, so it does not name `main`.

Four places tie a rule to the block `main`:

- `PaneKey::main` in `crates/mu-model/src/key.rs`. The core makes the pane of `main` of each new world in `State::world` of `crates/mu-model/src/state.rs`, and of no world in `Panes::new` of `crates/mu-model/src/state/lines.rs`.
- `Model::focused_pane` in `crates/mu-tui/src/model.rs`, which the scroll keys and the return to the bottom after a send use through `in_pane` of `crates/mu-tui/src/update.rs`.
- `draw_alert_bar` in `crates/mu-tui/src/view.rs`, which looks for the placed pane of `main`.
- `draw_output` in `crates/mu-tui/src/view.rs`, which draws the hint with no world in the pane of `main`.

The fallback plan `FALLBACK_LAYOUT` of `crates/mu-model/src/state/layout_set.rs` holds `main`, and it does not change.

## Goals / Non-Goals

**Goals:**

- One rule of the pane of a world, in `mu-model`, which the snapshot gives to each client.
- The terminal client keeps no rule of its own about `main`.

**Non-Goals:**

- The field `worlds` of the change output-worlds. The table of `main` still cannot set `all_worlds`.
- A new field of a layout file or of a client layer.
- A change of the text or the count of the notice of a stream with no output.

## Decisions

### D1: Remove one condition from the check of a layout

`check` in `crates/mu-config/src/layout/table.rs` drops the condition that an `output` has the id `main`. It keeps the other conditions: the table of `main` cannot set `all_worlds`, and an output shows the stream `notices`. The row of `output` in `BLOCKS` keeps its minimum of one. A second `main` stays bad, because the parser refuses an id that an earlier line placed.

Because the server and the client share this check, one edit makes the server, `mu layout show`, the command, the mouse and arrange mode accept a layout with no `main`. No second refusal exists in `mu-model` or `mu-tui` (explore.md, A1).

The scenario "The editor alone" now gives the reason of the notices, because the check of the tables runs before the count of the blocks when `Layout` builds a layout in `crates/mu-config/src/layout/mod.rs`. The order of the checks stays.

Alternative: keep the condition and add a field that turns it off for one layout. Rejected, because it adds a field to a stored format, which needs a migration, and the owner decided that the change adds no field.

Enforced by: the tests of the scenarios of the requirements "At most one output is the main output", "A bad sentence makes its layout bad" and "A layout always keeps an output of the notices".

### D2: No migration, because the format only accepts more

The change adds no field, no key and no name to a layout file or a client layer. It removes one condition of the check and adds none. So each file that the check took before the change, it takes after it, and the rule of the page contributing/stored-data asks for no migration. A build from before the change refuses a file with no `main`. That is a downgrade, which mu does not support. No journal format changes.

Enforced by: review of D1, and the existing tests of `crates/mu-config/tests/layout.rs`, which keep each layout with `main` good.

### D3: The rule of the pane of a world is in mu-model

A new function of `crates/mu-model/src/key.rs` gives the block of the pane of a world from a layout and the blocks in front of its stacks:

1. If the plan places `main`, the block `main`.
2. Else the output of the lowest-numbered output line of `Layout::steps`.
3. If that output is in a stack and another output is in front, the output in front.

The plan is a flat list, so step 2 gives one block also with nested splits. Only outputs stack, so step 3 gives an output. The key of the pane comes from `key_of`, so an output of all worlds gives the shared pane, as the owner chose (clarify.md, Q1). The stacks come from `collect_stacks` of `crates/mu-model/src/layouts.rs`, which becomes `pub(crate)`, and the front comes from `front_of` of the layout set, which `pane_next` uses today.

Alternative: put the rule in `mu-config`. Rejected, because the front of a stack is state of the client core, and a screen rule goes to `mu-model` (explore.md, K1).

Enforced by: the tests of the requirement "The pane of a world" in `crates/mu-model/tests/snapshot.rs`.

### D4: The snapshot names the pane of a world, and the core makes it

`Snapshot` in `crates/mu-model/src/edge.rs` gets the field `world_block`, the `BlockId` of the pane of the world in focus, or of no world. It is an owned value, so a later binding for Swift can carry it. A client finds the pane with `Snapshot::pane_of`, which already gives the key of an output through `key_of`, also for an output of all worlds. So the snapshot holds one copy of the fact, and no pane id that can drift from the block.

`world_block` belongs to the part `Layout` of the changes. `differs` of `crates/mu-model/src/state.rs` compares it for that part, and the follower of the property test in `crates/mu-model/tests/changes.rs` copies it with that part. So a client that copies only the changed parts gets it after a hide of `main` or a move of the focus.

The core makes the pane through `pane_at` of `crates/mu-model/src/state.rs` in three places: at the end of `State::new`, after the configuration applies, when a world comes, where `State::world` makes the pane of `main` today, and after each change that marks the part `Layout` of the outbox. Each call and each input that is no event marks that part today, so the third place also covers a move of the focus. `Panes::new` keeps its first pane for no world, so a core with no configuration yet still has a pane for the notices of the start. No pane goes away, so an id still names one pane.

`PaneKey::main` stays. It is the key of the block `main`, and many tests use it. It is no longer a rule of which pane is the pane of a world.

Alternative: give the block id and the pane id. Rejected, because `Snapshot::pane_of` is already the shared lookup of the key, so a pane id is a second copy of the same fact.

Enforced by: the tests of the requirement "A snapshot names the pane of a world" in `crates/mu-model/tests/snapshot.rs`.

### D5: The terminal client reads the pane of a world from the snapshot

- `Model::focused_pane` returns `Snapshot::pane_of` of `world_block`. So the scroll keys, the steps of the mouse wheel, the return to the bottom after a send, and Alt+Home and Alt+End act on it, through `in_pane`.
- One helper of `crates/mu-tui/src/view.rs`, `is_world_pane`, says whether a placed pane has `world_block` in front.
- `draw_alert_bar` draws over the placed pane for which `is_world_pane` is true.
- `draw_output` draws the hint with no world in the pane for which `is_world_pane` is true.

After this, `crates/mu-tui/src/view.rs` and `crates/mu-tui/src/model.rs` name no `BlockId::of(BlockKind::Output)`.

Enforced by: the tests of the scenarios of the requirements "Keys and the mouse scroll the pane", "Keys scroll the pane to its ends", "A hint with no world" and "A warning or an error shows in the alert bar". Review alone holds that the terminal client keeps no rule of its own.

### D6: No new rule for the notice, the confirmation and the device layer

The owner chose no change for three points (clarify.md, Q2 to Q4):

- The notice of the stream `main` keeps its text and its count. The requirement "The stream main of a layout with no main" states it for this case.
- A change that removes `main` goes through at once, with no second try. It is one more change through D1.
- An entry of `[world-layouts]` beats the field `layout` of a device layer, as today. A new scenario of the requirement "The client draws the layout of the world in focus" holds it.

The guide of the layouts gets a part about a second screen: a layout with no `main`, `quiet`, `mu client --device side`, and `/layout here side` for each game or world that has an entry in `global.toml`. Its sentence that each layout holds `main` becomes the rule that a layout holds at most one `main` and always an output of the notices. The decision page of the layout model loses the rule that each layout holds `main`. Neither page names an issue.

Enforced by: the tests named in the requirement map. Review alone holds the two pages.

### D7: The built-in layout and the fallback plan keep main

The built-in layout `default` of `crates/mu-config/src/layout/builtin.rs` keeps its four lines, `quiet = ["sent"]` and no table, so a player who never wrote a layout sees no change. The scenario "The default layout keeps main" holds it. `FALLBACK_LAYOUT` keeps `output` and `editor below main`. A layout with `main` behaves as before, so no change is needed. The test `the_fallback_layout_is_valid` of `crates/mu-model/src/state/layout_set/tests.rs` keeps it good.

### Other rules of the project

- No new trait and no seam, so the part "Seams" of the workspace page asks for nothing.
- No entry point, no exit point and no new call of the API, so the part "New code" of the telemetry decision asks for no span and no metric.
- No planned part of the target architecture, so no diagram changes.
- No third-party tool or library is new, so no task reads outside documentation.

## Risks / Trade-offs

- [A player hides `main` by mistake] → The notice of the stream `main` says that its lines do not show, unless the layout makes `main` quiet. Undo and Esc in arrange mode, and `/place output`, bring it back, and the table of `main` stays.
- [The pane of a world shows no line of that world, for example an output of only `pages`] → The owner accepted it (clarify.md, Q1). The player moves the pane of the world by the order of the lines.
- [A second screen draws the layout of a world entry of `global.toml`] → The guide shows `/layout here side` on that screen.
- [An older build gets a layout file with no `main` from a newer server] → mu supports no downgrade. The older build shows the notice of a bad layout and keeps its layout.

## Migration Plan

None. D2 gives the reason.

## Requirement map

| Requirement | Decision |
|---|---|
| The blocks of the screen | D1 |
| At most one output is the main output | D1, D2, D7 |
| A bad sentence makes its layout bad | D1 |
| The client draws the layout of the world in focus | D6 |
| A layout always keeps an output of the notices | D1, D6 |
| The pane of a world | D3, D4 |
| The stream main of a layout with no main | D6 |
| A warning or an error shows in the alert bar | D5 |
| Keys and the mouse scroll the pane | D5 |
| Keys scroll the pane to its ends | D5 |
| A hint with no world | D4, D5 |
| A snapshot names the pane of a world | D3, D4 |

## Reuse

- The check of a layout: `crates/mu-config/src/layout/table.rs`, one condition less.
- The rule of the pane of a world: `crates/mu-model/src/key.rs`, beside `key_of` and `Owner::of_output`, with the stacks of `crates/mu-model/src/layouts.rs` (`collect_stacks`) and the fronts of `crates/mu-model/src/state/layout_set.rs`.
- The value of the snapshot: `crates/mu-model/src/edge.rs`, in the form of `LayoutInfo` and `Front`.
- The making of a pane: `pane_at` of `crates/mu-model/src/state.rs`.
- The client: `crates/mu-tui/src/model.rs`, `crates/mu-tui/src/view.rs` and `crates/mu-tui/src/update.rs`, with no new module.
- The tests: `crates/mu-config/tests/layout.rs`, `crates/mu-cli/tests/layout.rs`, `crates/mu-cli/tests/client.rs`, `crates/mu-model/tests/snapshot.rs`, `crates/mu-model/tests/layout_edit.rs`, `crates/mu-tui/tests/app.rs` and `crates/mu-tui/tests/arrange.rs`, with their existing helpers.
- The pages: `docs/src/content/docs/guides/layouts.md` and `docs/src/content/docs/decisions/layout-model.md`.

## Invariants

- I1: Each layout that holds `main` and that the check took before the change, the check takes after it. Enforced: `crates/mu-config/src/layout/table.rs`. Test: the existing tests of `crates/mu-config/tests/layout.rs` and `crates/mu-cli/tests/layout.rs`, which stay green.
- I2: A good layout holds an output that shows the stream `notices`, and a change that leaves none is refused. Enforced: `crates/mu-config/src/layout/table.rs`. Test: `hide_main_while_no_other_output_shows_the_notices` in `crates/mu-cli/tests/client.rs`, and the existing `hide_the_only_output_of_the_notices`.
- I3: The table of `main` cannot set `all_worlds`. Enforced: `crates/mu-config/src/layout/table.rs`. Test: the existing `the_main_output_of_all_worlds` in `crates/mu-config/tests/layout.rs`.
- I4: The snapshot always names the block of the pane of a world, and the pane of that block is in its list of panes. Enforced: `crates/mu-model/src/state.rs`. Test: `no_world_and_a_layout_with_no_main`, `a_hide_of_main_moves_the_pane_of_the_world` and `a_move_of_the_focus_to_a_world_with_no_main` in `crates/mu-model/tests/snapshot.rs`, and the property `a_snapshot_and_the_later_changes_give_the_state` of `crates/mu-model/tests/changes.rs`.
- I5: In a layout with `main`, the pane of a world is the pane of `main`, so each existing screen stays the same. Enforced: `crates/mu-model/src/key.rs`. Test: `a_layout_with_main` in `crates/mu-model/tests/snapshot.rs`, and the existing tests of `crates/mu-tui/tests/app.rs`.

## Not covered

- Two screens that both leave out a stream each give the notice. A notice that knows the other screens of the person is not in this change.
- A pane of a world that shows no line of its world. The owner accepted it, and the scroll keys then act on that pane.
- An older build that reads a layout file with no `main`. mu supports no downgrade.
- A layout that places `main` behind another output of its stack. `main` stays the pane of the world, as today, so the alert bar does not draw while `main` is behind. The rule of the stack applies only to a layout with no `main`, as the owner chose (clarify.md, Q1).
