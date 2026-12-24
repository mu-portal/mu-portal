# Design

## Context

See `proposal.md` for the reason and `explore.md` for the choices C1 to C18 and the facts. These facts shape the design:

- `press_left` in `crates/mu-tui/src/update.rs` already finds the pane under the pointer: `geometry::solved_now`, then `Solved::pane_at`, then `geometry::front`, then `Model::pane_of_block`. The area of a pane includes its title row. `pane_of_block` gives the pane of the tab in front.
- Each scroll action goes through `in_pane`, which takes `Model::focused_pane`, the pane of the current world. That is the pane of `main` also when another output is in front of `main`.
- `Snapshot::pane_of` gives no pane for an output that has no line yet.
- `mouse_event` returns before `wheel` on a small screen, while the journal loads, with an open modal and in arrange mode. This change does not touch those branches.
- `Action::Submit` runs `submit`, which also runs a typed command, and then returns the pane of the world to the bottom.
- Each client keeps its scroll positions. The core in `mu-model` does not know them.
- Only outputs share a stack, so the block in front of a stack with an output is an output.

## Goals / Non-Goals

**Goals:**

- The wheel finds its pane with the functions that the press uses.
- One place that decides which pane a scroll action moves.

**Non-Goals:**

- A change of `mu-model`, of the API or of stored data.
- A new meaning of the focus. The focus stays the place where the keys go. The code and the docs say "the pane that has the scroll keys".

## Decisions

### D1: A scroll action gets its block from its caller

`run_entry` keeps its signature and calls a new `run_entry_in(model, entry, arg, over)`, where `over` is an `Option<BlockId>`. `act` passes `over` to the four scroll actions. They take the block `over`, or with `None` the block in front of the pane of D3. `wheel` gives `Some` block, and each other caller gives `None`. So a wheel step still cancels an armed quit and still checks the edit of the editor, as before.

A scroll action then takes `Model::pane_of_block` of its block. The core makes the pane of an output at its first line, so an output with no line has no pane, and the action moves nothing. It never falls back to another pane.

`in_pane` takes the pane as an argument. `Action::Submit` passes `focused_pane`, as before.

Alternative: a field of the model that holds the block of the wheel for one step. A field can stay set after the step, and an argument cannot.

### D2: The wheel uses the lookup of the press

`wheel` gets the column and the row. It takes the placed pane of `Solved::pane_at` if it holds an output, or else the default place of D3, and gives the block of `geometry::front`. These are the functions that `press_left` calls, and `press_left` does not change. So no new lookup exists. The entry of the step comes from the keymap as before. An entry that is not a scroll entry ignores `over`.

### D3: The model holds the id of the chosen block

`Model` gets the field `scroll_block: Option<BlockId>`. `None` means the default place. Two functions in `geometry.rs` give a placed pane:

- `default_place(model, &Solved)`: the pane whose stack holds `seen.world_block`, or else the first output pane of `Solved::panes`.
- `scroll_place(model, &Solved)`: the pane whose stack holds `scroll_block`, or else `default_place`.

The block that scrolls is the one in front of the place. The field keeps an id that the screen does not have. So the choice is there again after a switch back to the world, or after the block comes back. The rule is computed at each use, so no event can leave the field and the screen in disagreement.

`is_world_pane` in `view.rs` asks another question: whether the pane of the world shows. The alert bar and the hint need that, and they keep it. It is false for a stack with `main` behind `chat`, and the scroll keys need a pane there. `default_place` looks at the whole stack for that reason. Both read `world_block`, so the rule of the block has one copy, in `mu-model`.

Alternative: the `PaneId`. It changes with the world and with a tab, and then the choice is lost.

### D4: scroll-next steps through the placed panes

`Action::ScrollNext` lists the panes of `solved_now` that hold an output, in the order of `Solved::panes`. That is the order of the screen, because the solver goes through the parts of each split in their order. It is not the order of the lines of the plan. The entry finds `scroll_place`, which is always in the list, and takes the next pane, and after the last one the first. If that is `default_place`, the field becomes `None`. Else it becomes the id of the block in front. This follows `editor_next`. With fewer than two output panes, the entry returns first, so it does not erase the id of a block that the screen does not show.

### D5: A rename moves the id

`Model::follow_swaps` already sees each rename. If the owner of the swap is the world that was the current one in the last snapshot, and `scroll_block` is `swap.from.id`, it becomes `swap.to.id`, much as the input focus does in `Editors::swap`. The last snapshot counts, because a change of the current world ends arrange mode and takes back an unsaved rename in the layout of the world that it leaves. The core does both in one step. If `scroll_block` is `swap.to.id`, it becomes `None`, because the id then names a block that the user did not choose.

### D6: The title row uses a new part

A new `draw_scroll_title` in `view.rs` runs after the panes and before arrange mode, as `draw_alert_bar` does. If `scroll_place` is not `default_place`, it finds the name of the block in front with `title_cells` and draws that name again with `Part::TitleScroll`, inside the area of the pane. The function gets the `Solved` of the frame, so the type of the draw functions does not change. The names of the tabs and the other blocks keep their parts. If the name is past the edge of a narrow pane, it moves left to the edge, over the names before it. In arrange mode it keeps its place, because the badges show between the names. Otherwise the text of the row does not change. The cells of a click stay the same in both cases.

The element follows lazygit and Zellij, which mark the active pane in its title or frame. It differs because the mark shows only when the choice is not the default. `reverse` works on each terminal, as contributing/tui-style asks.

### D7: The pane records its end when it leaves the bottom

`PaneState` gets the field `left_at`, the number of the line one past the newest line at the moment when `anchor` changed from `None` to `Some`. It is a `u64`, because `LineId` has no default value and `PaneState` needs one. The anchor changes in several functions, so one private `set_anchor` writes both fields, and each writer of the anchor calls it. Lines wait below if the anchor is `Some` and the number of `end()` is greater than `left_at`. A line that arrives at the bottom before the scroll counts as shown. `clear` sets no anchor, so it leaves no mark.

The pane already draws its bar with the `Scrollbar` of ratatui. If lines wait and the bar has two rows or more, the pane gives it `↓` as the end symbol, with the style of `Part::ScrollUnseen` as the end style. The track then ends above the mark, so the mark hides no part of the thumb. With one row, the widget has no track left beside the symbol and draws nothing at all, so the pane gives no symbol there, and the thumb stays. A bar of no row draws nothing. The source of the pinned version of ratatui-widgets shows both facts.

The widget gets the style through `Look`, which already holds the theme. The bar covers the finished rows only, so the mark is above an unfinished line. A pane with no scroll bar shows each line, so it needs no mark.

The element follows WeeChat (`-MORE(50)-`) and clients that show `↓` with a text. It differs because it takes one cell of the bar and no row.

Alternative: the mark while the pane is scrolled back at all. The bar already shows that.

### D8: Enter on a scroll command moves only by the command

`submit` tells its caller whether the text ran an entry of `Group::Scroll`. A refused command runs no entry. If one ran, `Action::Submit` and `Action::SubmitLines` do not return the pane of the world to the bottom. `scroll-next` is in that group too.

Alternative: return the pane to the bottom first and then run the command. Then two typed pages give the same rows as one.

### D9: The entry, the keys and the parts

- `scroll-next` goes into `crates/mu-config/src/entries.rs` and into the registry in the group Scroll, with the description "give the scroll keys to the next output pane". The dictionary of the commands has both words.
- `default-keys.toml` gets `"alt+s"` and `"leader s n"` in the context of the panes.
- `Part` gets `TitleScroll` and `ScrollUnseen`, with the values of the spec.

### What enforces each rule

The tests of the scenarios enforce each requirement. The dictionary test covers the name of the entry. `pnpm keys:check` compares the tables of the guide with the default keys. Review alone covers the text of the docs.

### Telemetry, seams and stored data

The change adds no entry point, no exit point and no seam, so it needs no span, no metric and no contract test. It changes no format of stored data. The one fact about a third-party tool is the end symbol of D7, and it was read in the source of the pinned version.

## Risks / Trade-offs

- [A player forgets that another pane has the scroll keys] → The title is in reverse, and `scroll-next` goes on to the pane of the world.
- [Alt+S sends another character on a macOS terminal that does not use Option as Alt] → `leader s n` works on each terminal, and each default key with Alt has the same limit.
- [A layer already binds Alt+S] → The binding of the layer replaces the default.
- [The thumb moves by up to one row when the mark comes or goes, because the track is one row shorter] → The rows of text do not move.

## Migration Plan

None. A return to the older build needs a layer with no `scroll-next`, no `title-scroll` and no `scroll-unseen`.

## Requirement map

| Requirement | Decision |
|---|---|
| The wheel scrolls the pane under the pointer | D1, D2 |
| One output pane has the scroll keys | D1, D3 |
| The default pane of the scroll keys | D3 |
| The entry scroll-next gives the scroll keys to the next output pane | D4, D9 |
| The scroll keys stay with their block | D3, D5 |
| The choice of a pane for the scroll keys ends | D4, D5 |
| The title row shows the pane with the scroll keys | D6 |
| A typed scroll command keeps the scroll position | D8 |
| Keys and the mouse scroll the pane | D1, D2, D8 |
| Keys scroll the pane to its ends | D1, D3 |
| A scrolled pane marks the newer lines below | D7 |
| The scroll parts have a style | D9 |
| The built-in styles of the scroll parts | D9 |
| The default sequences of the panes | D9 |

## Reuse

- The lookup of the pane under the pointer: `solved_now` and `front` in `crates/mu-tui/src/geometry.rs`, as `press_left` in `crates/mu-tui/src/update.rs` uses them.
- The default place: `world_block` of the snapshot, from `crates/mu-model/src/key.rs`.
- `scroll-next`: `editor_next` in `crates/mu-tui/src/update.rs`.
- The rename of the id: `follow_swaps` in `crates/mu-tui/src/model.rs` and `swap` in `crates/mu-tui/src/model/editors.rs`.
- The title: `draw_alert_bar` in `crates/mu-tui/src/view.rs` and `title_cells` in `crates/mu-tui/src/geometry.rs`.
- The mark: the scroll bar in `crates/mu-tui/src/pane.rs`, and `Look` in `crates/mu-tui/src/window.rs`.
- The entry, the keys and the parts: `crates/mu-config/src/entries.rs`, `crates/mu-tui/src/registry.rs`, `crates/mu-config/src/default-keys.toml` and `crates/mu-config/src/theme.rs`.

## Invariants

- I1: A wheel step that runs one of the six scroll entries moves at most one pane, and never changes which pane has the scroll keys. Enforced: `crates/mu-tui/src/update.rs`. Test: `a_wheel_step_moves_one_pane` in `crates/mu-tui/tests/update.rs`, a property test over cells of the screen, the six entries and an output with no line.
- I2: If the screen shows an output pane, a pane on the screen has the scroll keys. Enforced: `crates/mu-tui/src/geometry.rs`. Test: `the_scroll_keys_have_a_pane` in `crates/mu-tui/tests/update.rs`, a property test over `scroll-next`, `pane-next` on a stack with `main`, hidden blocks, renames, world switches and screen sizes from the minimum up.
- I3: A pane at its bottom shows no mark. Enforced: `crates/mu-tui/src/pane.rs`. Test: `no_mark_at_the_bottom` in `crates/mu-tui/tests/pane.rs`, a property test over scrolls and new lines.
- I4: The mark is only in a cell of the scroll bar. Enforced: `crates/mu-tui/src/pane.rs`. Test: `the_mark_stays_in_the_scroll_bar` in `crates/mu-tui/tests/pane.rs`, for areas of 0, 1 and 2 rows, with and without an unfinished line, at the row 0 and below a row that keeps its cells.

## Not covered

- A scroll bar of one row shows no mark, because the thumb takes its only cell.
- After Enter, the pane of the world returns to its bottom also when another output is in front of it, as before. The output in front does not move.
- A pane with no row for a line can have the scroll keys. Then the keys show no effect. Its title row shows the choice, and the next Alt+S goes on.
- A rename in the layout of a world that is not the current world, or that becomes the current world in the same step, does not move the choice, because the choice names a block of the layout on the screen.
- The choice is one id for the layouts of all worlds. So a rename of that block in the layout of one world ends the choice in the layout of another world that has its own block of the same id.
- In a narrow stack, a click on the name that moved to the edge acts on the name that it covers.
- A terminal that sends no mouse events gives no wheel step. The scroll keys work there.
- A line that comes while the pane is at the bottom, but before the next frame, counts as shown.
