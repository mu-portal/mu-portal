# Design

## Context

See `proposal.md` for the reason and `explore.md` for the choices C1 to C14 and the facts. These facts shape the design:

- `press_left` in `crates/mu-tui/src/update.rs` already finds the pane under the pointer: `geometry::solved_now`, then `Solved::pane_at`, then `geometry::front`, then `Model::pane_of_block`. The area of a pane includes its title row. `pane_of_block` gives the pane of the tab in front.
- Each scroll action goes through `in_pane`, which takes `Model::focused_pane`, the pane of the current world.
- `mouse_event` returns before `wheel` on a small screen, while the journal loads, with an open modal and in arrange mode. This change does not touch those branches.
- `Action::Submit` runs `submit`, which also runs a typed command, and then returns the pane of the world to the bottom.
- Each client keeps its scroll positions. The core in `mu-model` does not know them.
- Only outputs share a stack, so the block in front of a stack with an output is an output.

## Goals / Non-Goals

**Goals:**

- One function that finds the output pane at a cell, for the press and for the wheel.
- One place that decides which pane a scroll action moves.

**Non-Goals:**

- A change of `mu-model`, of the API or of stored data.
- A new meaning of the focus. The focus stays the place where the keys go. The code and the docs say "the pane that has the scroll keys".

## Decisions

### D1: A scroll action gets its pane from its caller

`run_entry` keeps its signature and calls a new `run_entry_in(model, entry, arg, over)`, where `over` is an `Option<PaneId>`. `act` passes `over` to the four scroll actions. They move `over`, or with `None` the pane of D3. `wheel` gives `Some` pane, and each other caller gives `None`. So a wheel step still cancels an armed quit and still checks the edit of the editor, as before.

`in_pane` takes the pane as an argument. `Action::Submit` passes `focused_pane`.

Alternative: a field of the model that holds the pane of the wheel for one step. A field can stay set after the step, and an argument cannot.

### D2: The wheel uses the lookup of the press

A new `output_at(model, column, row) -> Option<PaneId>` in `update.rs` holds the lookup that `press_left` has now, and `press_left` calls it for an output. `wheel` gets the column and the row and passes `output_at(..).or_else(|| model.focused_pane())`. A rule, an editor, the tabs and the statusline give no output, so the pane of the world moves. The entry of the step comes from the keymap as before. An entry that is not a scroll entry ignores `over`.

### D3: The model holds the id of the chosen block

`Model` gets the field `scroll_block: Option<BlockId>`. `None` means the pane of the world.

- `geometry::scroll_place(model, &Solved)` gives the placed pane whose stack holds `scroll_block`. It gives `None` if no pane on the screen holds it, or if that pane is the pane of the world.
- `Model::scroll_pane` gives the `PaneId` of the block in front of that place, or `focused_pane`.
- The field keeps an id that the layout on the screen does not have. So the choice is there again after a switch back to the world, or after the block comes back.

The rule is computed at each use, so no event can leave the field and the screen in disagreement.

Alternative: the `PaneId`. It changes with the world and with a tab, and then the choice is lost.

### D4: scroll-next steps through the placed panes

`Action::ScrollNext` lists the panes of `solved_now` that hold an output, in the order of `Solved::panes`, which is the order of the plan. It finds the pane that has the scroll keys and takes the next one, and after the last one the first. If that is the pane of the world, the field becomes `None`. Else it becomes the id of the block in front. This follows `editor_next`.

### D5: A rename moves the id

`Model::follow_swaps` already sees each rename. If the owner of the swap is the current world and `scroll_block` is `swap.from.id`, it becomes `swap.to.id`, as the input focus does in `Editors::swap`.

### D6: The title row uses a new part

`title_row` draws the name of the block in front with `Part::TitleScroll` instead of `Part::TitleFront`, if `scroll_place` gives this pane. The names of the tabs and the other blocks keep their parts. The text of the row does not change, so the cells of a click stay the same. `draw_output` passes the answer, so the plan is solved one time for each frame.

The element follows lazygit and Zellij, which mark the active pane in its title or frame. It differs because the mark shows only when the choice is not the default. `reverse` works on each terminal, as contributing/tui-style asks.

### D7: The pane records its end when it leaves the bottom

`PaneState` gets the field `left_at: LineId`, one past the newest line at the moment when `anchor` changed from `None` to `Some`. The anchor changes in several functions, so one private `set_anchor` writes both fields, and each writer of the anchor calls it. Lines wait below if the anchor is `Some` and `end()` is greater than `left_at`. A line that arrives at the bottom before the scroll counts as shown. `clear` sets no anchor, so it leaves no mark.

After the render of the scroll bar, the pane writes `↓` in the last cell of the bar with the style of `Part::ScrollUnseen`. The widget gets the style through `Look`, which already holds the theme. The bar covers the finished rows only, so the mark is above an unfinished line. A pane with no scroll bar shows each line, so it needs no mark.

The element follows WeeChat (`-MORE(50)-`) and clients that show `↓` with a text. It differs because it takes one cell of the bar and no row.

Alternative: the mark while the pane is scrolled back at all. The bar already shows that.

### D8: Enter on a scroll command moves only by the command

`submit` tells its caller whether the text ran an entry of `Group::Scroll`. If it did, `Action::Submit` and `Action::SubmitLines` do not return the pane of the world to the bottom. `scroll-next` is in that group too.

Alternative: return the pane to the bottom first and then run the command. Then two typed pages give the same rows as one.

### D9: The entry, the keys and the parts

- `scroll-next` goes into `crates/mu-config/src/entries.rs` and into the registry in the group Scroll, with the description "give the scroll keys to the next output pane". The dictionary of the commands has both words.
- `default-keys.toml` gets `"alt+s"` and `"leader s n"` in the context of the panes.
- `Part` gets `TitleScroll` and `ScrollUnseen`, with the values of the spec.

### What enforces each rule

The tests of the scenarios enforce each requirement. The dictionary test covers the name of the entry. `pnpm keys:check` compares the tables of the guide with the default keys. Review alone covers the text of the docs.

### Telemetry, seams and stored data

The change adds no entry point, no exit point and no seam, so it needs no span, no metric and no contract test. It changes no format of stored data. It uses no fact about a third-party tool that the code does not use already.

## Risks / Trade-offs

- [A player forgets that another pane has the scroll keys] → The title is in reverse, and `scroll-next` goes on to the pane of the world.
- [Alt+S sends another character on a macOS terminal that does not use Option as Alt] → `leader s n` works on each terminal, and each default key with Alt has the same limit.
- [A layer already binds Alt+S] → The binding of the layer replaces the default.
- [The mark hides the end of the thumb] → The thumb is at the foot only near the bottom, and there the mark is the more useful sign.

## Migration Plan

None. A return to the older build needs a layer with no `scroll-next`, no `title-scroll` and no `scroll-unseen`.

## Requirement map

| Requirement | Decision |
|---|---|
| The wheel scrolls the pane under the pointer | D1, D2 |
| One output pane has the scroll keys | D1, D3 |
| The entry scroll-next gives the scroll keys to the next output pane | D4, D9 |
| The scroll keys stay with their block | D3, D5 |
| The title row shows the pane with the scroll keys | D6 |
| A typed scroll command keeps the scroll position | D8 |
| Keys and the mouse scroll the pane | D1, D2, D8 |
| Keys scroll the pane to its ends | D1, D3 |
| A scrolled pane marks the newer lines below | D7 |
| The scroll parts have a style | D9 |
| The built-in styles of the scroll parts | D9 |
| The default sequences of the panes | D9 |

## Reuse

- The lookup of the pane under the pointer: `crates/mu-tui/src/geometry.rs`, as `press_left` in `crates/mu-tui/src/update.rs` uses it.
- `scroll-next`: `editor_next` in `crates/mu-tui/src/update.rs`.
- The rename of the id: `follow_swaps` in `crates/mu-tui/src/model.rs` and `swap` in `crates/mu-tui/src/model/editors.rs`.
- The title: `title_row` in `crates/mu-tui/src/view.rs`.
- The mark: the scroll bar in `crates/mu-tui/src/pane.rs`, and `Look` in `crates/mu-tui/src/window.rs`.
- The entry, the keys and the parts: `crates/mu-config/src/entries.rs`, `crates/mu-tui/src/registry.rs`, `crates/mu-config/src/default-keys.toml` and `crates/mu-config/src/theme.rs`.

## Invariants

- I1: A wheel step moves at most one pane, and never changes which pane has the scroll keys. Enforced: `crates/mu-tui/src/update.rs`. Test: `a_wheel_step_moves_one_pane` in `crates/mu-tui/tests/update.rs`, a property test over cells of the screen.
- I2: If the layout on the screen has an output, a pane on the screen has the scroll keys. Enforced: `crates/mu-tui/src/model.rs`. Test: `the_scroll_keys_have_a_pane` in `crates/mu-tui/tests/update.rs`, a property test over `scroll-next`, hidden blocks, renames and world switches.
- I3: A pane at its bottom shows no mark. Enforced: `crates/mu-tui/src/pane.rs`. Test: `no_mark_at_the_bottom` in `crates/mu-tui/tests/pane.rs`, a property test over scrolls and new lines.

## Not covered

- A pane with no row for a line can have the scroll keys. Then the keys show no effect. Its title row shows the choice, and the next Alt+S goes on.
- A rename in the layout of a world that is not the current world does not move the choice, because the choice names a block of the layout on the screen.
- A terminal that sends no mouse events gives no wheel step. The scroll keys work there.
- A line that comes while the pane is at the bottom, but before the next frame, counts as shown.
