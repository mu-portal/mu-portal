# Design

## Context

See proposal.md for the reason, and explore.md for the facts and the choices of the owner.

Arrange mode is in `crates/mu-tui/src/arrange.rs`. The state `Arrange` holds the pick, the second block, the undo list and the block of a drag. `draw_arrange` in `crates/mu-tui/src/view.rs` draws a reversed mark in the corner of each pane, the landing part of a drag and the last row. In the mode, `mouse_event` in `crates/mu-tui/src/update.rs` sends each report of the mouse to `arrange_mouse`, so no border is active. `active_line` in `crates/mu-tui/src/view.rs` gives no rule in the mode.

Three facts shape the design:

- A layout holds at most 14 blocks, because `BLOCKS` in `crates/mu-config/src/layout/block.rs` caps each kind. The list of `arrange-add` uses the slots after the blocks of the screen, and no slot above 14 is ever in use.
- The server merges the layers of `[keys.arrange]`, but the default keys of the mode are in `Keymap::arrange` of the client. So only the client knows the keymap that the mode uses.
- The rules of the chrome ask for a theme part for each element, no background in the built-in theme, and tests on cells and `insta` snapshots.

## Goals / Non-Goals

**Goals:**

- One place computes where each element of the mode is on the screen. The draw code and the mouse code both read it, so a click acts on what the screen shows.
- Each new look has a theme part, and state never shows by color alone.
- No stored value changes its meaning.

**Non-Goals:**

- A change of the layout rules or of `mu-config::layout`. The mode only makes changes that the model has today.
- A new entry, a renamed entry or a step of `mu migrate`.
- A step to 16 colors, the help in the mode, and the other items that proposal.md leaves out.

## Decisions

### D1: The movement letters are default keys, and the arrow keys stay

`Keymap::arrange` in `crates/mu-tui/src/keymap.rs` binds `h`, `j`, `k` and `l` to the four place entries, and then the arrow keys to the same entries. The mode shows the first key of an entry, and `keys_of` gives the keys in the order of the binds, so the last row shows the letters. The 22 other letters go, in the order of the alphabet, to `arrange-pick-1` to `arrange-pick-22`.

Alternative: remove the arrow keys and write the four bindings into each saved table with a step of `mu migrate`. A layer holds only the bindings that the player wrote, so a step cannot tell who uses the arrow keys. The owner chose to keep them.

No stored value changes: no entry and no key name is renamed, and a binding in a layer still replaces the default of its key. So the rule for stored data asks for no migration. The marks of the slots 8 and up have a new default letter, which a change note states.

Enforced by the tests of the default keymap in `crates/mu-tui/tests/keymap.rs`, and by the test `the_guide_lists_every_default_key` there, which compares the guide with the keymap.

### D2: A pick slot is a checked number, and the count has one place

A new type `Slot` in `crates/mu-tui/src/arrange.rs` holds a number from 1 to `PICK_SLOTS`. `ArrangeAct::Pick` in `crates/mu-tui/src/update.rs` takes a `Slot`, so slot 0 cannot exist. The constant `PICK_SLOTS` is 26, in `crates/mu-config/src/entries.rs`, beside the names of the pick entries. `crates/mu-tui/src/registry.rs`, `crates/mu-tui/src/keymap.rs` and `crates/mu-tui/src/arrange.rs` read it, and a test compares it with the count of the pick entries. A unit test beside `Slot` makes sure that 0 and `PICK_SLOTS` plus 1 give no `Slot`, and that 1 and `PICK_SLOTS` give one.

Alternative: 32 slots with the digits as marks and six new entries. The explore record first chose this on a wrong fact. A layout holds at most 14 blocks, so the 22 letters cover each slot in use, and six more entries could never pick a block.

### D3: One model of the overlay, for the draw and for the mouse

A new module `crates/mu-tui/src/arrange_view.rs` holds a pure function. It takes the solved layout, the layout, the state of the mode, the arrange keymap and the cell of the mouse. It gives an `Overlay`:

- for each pane: its area below a title row, its part, the kind of its frame, its mark with the area and the form of the mark, the marks of its title row with their cells, and its touch points with their cells and their hit cells
- the area where the pick lands, for a drag and for the mouse over a touch point
- the parts of the last row, each with its text, its cells and its entry

`draw_arrange` in `crates/mu-tui/src/view.rs` draws the `Overlay`. `arrange_mouse` in `crates/mu-tui/src/arrange.rs` asks the same `Overlay` what a cell is: a touch point, a part of the last row, a name of a title row, or a pane. The mode builds the `Overlay` with the function that the draw uses, from the same inputs.

Alternative: compute the cells in the draw code and again in the mouse code. Two copies of the geometry of this many elements drift apart. `crates/mu-tui/src/geometry.rs` already gives the cells of a title row to the draw and to the mouse, and the `Overlay` follows that pattern.

Enforced by the type: the mouse code has no other source of a cell. Tests on cells in `crates/mu-tui/tests/arrange.rs` click the cell where the buffer shows a point.

### D4: The frame, the badge and the large mark

The frame is the widget `Block` of ratatui with the border type `Plain`, `Thick` or `Double`, drawn over the outer cells of the area of the pane below its title row. It needs 3 rows and 5 columns.

The mark is the first key of the pick entry of the slot, or else its first wheel step, in uppercase. `unicode-width`, which the workspace has, gives its width in display columns.

The large form comes from the crate `tui-big-text`, with its pixel size of half a cell in height. Each character is then 8 columns by 4 rows. The client draws it only for a mark of printable ASCII characters, in a framed area of at least 6 rows and 8 columns for each character and 4 more. So the choice of the form does not depend on which characters the font of the crate holds. In each other case the mark is a badge: the mark with one cell on each side. For the picked block those two cells hold `┃`, and for the second block `║`, so a pane with no frame also shows its state by a shape.

Alternative: write the eight-by-four letters by hand, or draw the mark as one bold cell. The first copies a font that a maintained crate has. The second is what the mode does today, and it is not what the owner asked for.

The crate adds `font8x8`, `derive_builder` and `darling` to the lock file. A task runs `cargo deny` on them, and a task reads the current documentation of the crate before the code depends on its API. `cargo check` with the crate finished on the fork of ratatui, with one `ratatui-core` in the tree.

### D5: The color of a pane

The function of D3 counts the panes in the order of the pick slots of their first blocks. Pane N takes the part `arrange-pane-1` to `arrange-pane-6` of its turn. If a pane that touches it and comes before it has that part, it takes the next part in turn that no such pane has. The search goes up from the part of its turn to part 6, and then on from part 1. With none free, it keeps the part of its turn. If at most one cell lies between two panes in a row or in a column, the two panes touch. A rule or a divider is one such cell.

The result depends only on the solved layout, so a pane keeps its color while the pick changes. The rule is one function over the areas of the panes in the order of their slots, and a unit test beside it gives it twelve areas in two columns, so that the search goes past part 6.

Alternative: twelve parts, or a full graph coloring. Six colors that the palette of the theme has are enough for the most common layouts, and the frame and the mark separate two panes of one color.

### D6: A move past a neighbor

With one block of the screen picked and no second block, a place entry finds the neighbor on that side: of the panes that touch the pane of the pick on that side, the one with the most cells along the shared edge, and of two with the same count the one with the lower slot. The change is `Change::Place` with `Place::Beside` of the block in front of the neighbor on that side. That is the change that a drag to that side of the neighbor makes today. A new block has no pane, so it has no neighbor, and the mode shows a reason.

Alternative: move the block one step in the tree of the layout. A player sees panes and not the tree, and one step in the tree often changes nothing on the screen.

### D7: Touch points and clicks

The function of D3 gives the points only while a block is picked. An arrow is on the middle of each side of a frame. A pane with no frame and at least 18 columns has its four arrows in its first row. The stack point is two cells after the mark. The hit cells of a point are its cell and the cells beside it in its row inside the pane. A cell beside two points is a hit cell of neither, so a click there is a click on the pane.

`arrange_mouse` keeps what the press was on: a point, a part of the last row, a title row, a border, or a pane with its block. A press on a title row or on a border starts the drag of `Edits`, as `press_left` of `crates/mu-tui/src/update.rs` does outside the mode. A title row below another pane moves the rule above it, so a press there is both. The release decides:

- on the same point or the same part of the row: run it
- in the same pane, and not on one point: a click on the pane, which picks, changes the pick or ends it
- in another pane: the drop of a drag, as today
- after a press on a title row or a border and a move: the end of a resize (D8)
- after a press on a title row and no move: `Release::Click`, a click on the mark or the name under the press, which picks that block
- after a press on a rule or a divider and no move: nothing

A point of the pane of the pick runs the move of D6. A point of another pane runs the place or the stack that the keys run with that pane as the second block.

A report of a move with no button down sets the cell of the mouse in the state, and the function of D3 marks the point under it and the landing area. The client already asks the terminal for each move of the mouse.

### D8: A border in the mode, and the start of the mode during a drag

`Edits` in `crates/mu-tui/src/model/edits.rs` holds the drag of a border. In the mode, a press on a border that a drag can move starts that same drag, and each report moves the border as outside the mode. The release differs: outside the mode it saves the layout, and in the mode it adds one step to the undo list of `Arrange` with the layout from before the press, and saves nothing. `active_line` in `crates/mu-tui/src/view.rs` gives the rule under the mouse in the mode too.

`Model::start_arrange` in `crates/mu-tui/src/arrange.rs` first takes a drag from `Edits`. If the drag moved its border, it ends the edit of the drag with a save, as `release_left` does for `Release::Moved`. Only then it begins the edit of the mode. In the other order, `begin_edit` finds the open edit of the drag and starts no new one, so nothing is saved and Esc puts the old size back. `Edits::start_arrange` cannot do this, because it has no edit to end.

`arrange_save` and the cancel that ends the mode call `take_arrange`, which keeps a drag. Both also drop the drag. Each other end of the mode goes through `Edits::end`, which drops it today. So no drag lives across the start or the end of the mode.

Alternative for the start: put back the layout from before the drag. The size on the screen is what the player sees, and a release keeps it.

### D9: The last row as parts

The function of D3 builds the row as a label and a list of parts. A part holds its keys, each with its entry, its word, and whether the fit can drop it. The key of a part is the first key of its entry, or else the first wheel step. A plain `plus` shows as `+`. One function gives the first key or wheel step of an entry, for the mark of D4 and for a part of the row. A part whose entries have neither is left out. The fit drops the last part that it can drop until the row fits the width. The parts of `arrange-save` and of `arrange-cancel` stay.

The forms are those of the delta spec: no pick, the list of `arrange-add`, a pick, a new block, a pick with a second block, and the reason of a refused change. The undo part shows while the undo list holds a step. The part `arrange-pick-N no key` shows for the lowest slot of a block of the screen that has no key and no wheel step.

A click on a part with one entry sends the `ArrangeAct` of that entry through `arrange_act`, the path of a key. A click on a key name of a part with more than one entry sends the act of that key.

### D10: The check of the keys that leave the mode

`crates/mu-tui/src/config.rs` applies a configuration and builds the arrange keymap from the default keys and the merged bindings. After that, it asks the keymap for the keys and the wheel steps of `arrange-save`, `arrange-cancel` and `client-quit`. If none of the three has one, it keeps `Keymap::arrange()` and says a warning with `Model::say`. The check runs for each configuration that the client gets.

The issue proposed a notice of the layer from the server. The server does not hold the default keys, so it cannot tell that a table leaves the mode with no key. The layer stays good, and `mu config show` still lists its bindings.

### D11: The theme parts

`Part` in `crates/mu-config/src/theme.rs` gets fourteen values: `arrange-pane-1` to `arrange-pane-6`, `arrange-badge`, `arrange-picked`, `arrange-content`, `arrange-drop`, `arrange-touch`, `arrange-touch-active`, `arrange-row` and `arrange-key`. `Theme::builtin` sets them as the delta spec of `client-theme` says. `crates/mu-tui/src/theme.rs` gives the style of a part, and the draw code adds one style to another with the patch of a ratatui style, as it does for `modal-match`.

The draw order is: the panes as outside the mode, then `arrange-content`, then the frames, the marks, the marks of the title rows, the touch points, then `arrange-drop` on the landing area, then the last row. The draw code adds `arrange-content` only to the cells of a pane that the `Overlay` gives to no frame, mark or touch point. The style of a frame, a mark or a point removes no modifier, so such a cell stays dim after `arrange-content`, and the delta spec forbids that.

Alternative: reuse `rule-active`, `modal-key` and `modal-selected`. A player who changes the look of a modal then changes the mode too.

Enforced by the test `the_built_in_values` in `crates/mu-config/tests/theme.rs` and by the test `no_background` in `crates/mu-cli/tests/client.rs`.

### D12: What the change does not add

- No trait and no seam, so no contract test.
- No entry point, exit point or seam, so no span and no metric. The mode runs inside the update loop of the client, which the telemetry of the client already covers.
- No change of stored data, so no migration, no library for one and no test with old data. D1 says why.
- No part of the target architecture. The page `architecture/terminal-client.mdx` gets new text for the mouse in the mode, and no diagram changes.
- No spike. The one unknown, the build of `tui-big-text` on the fork of ratatui, is tested in the explore record.

### D13: Tests

Each scenario is a test on the cells of a `Buffer` in `crates/mu-tui/tests/arrange.rs`, as the tests of the mode are today, or a test with a server in `crates/mu-cli/tests/client.rs` for a scenario that starts `mu client`. tasks.md names each test. Five `insta` snapshots in `crates/mu-tui/tests/arrange.rs` hold the look of the mode: no pick, a pick, a second block, the list of blocks, and a stack. A snapshot shows which letter a large mark draws, which a test on cells does not name.

Review alone covers no scenario.

## Risks / Trade-offs

- [A terminal draws `◀`, `▲`, `◆` or a frame character two cells wide] → The chrome already uses box characters of the same class, and the client writes each one into one cell. Not tested, as proposal.md says.
- [The frame hides the first and the last row of text of a pane, and its first and last column] → The mode is short, the text is dim under it, and Esc or Enter shows the text again. The owner chose the frame.
- [A new release of `tui-big-text` changes the size of a letter] → Renovate opens a pull request for it, and the test `a_large_mark` and the snapshots fail on a letter of another size.
- [A click and a drag are hard to tell apart] → The rule is that of a title row outside the mode: a release in the pane of the press is a click, and a release in another pane is a drop.
- [The change is large] → The task groups each build and pass alone, so the work can go in a stack of pull requests.
- [Six colors repeat from the seventh pane on] → The neighbor rule keeps two panes that touch apart while a color is free, and the frame and the mark show each pane.

## Requirement map

| Requirement | Decision |
|---|---|
| Arrange mode marks each block | D3, D4 |
| Arrange mode moves a block with a drag | D3, D7, D11 |
| The default keys of arrange mode | D1 |
| The marks and the last row show the keys of the arrange keymap | D4, D9 |
| The default marks skip the movement letters | D1, D2 |
| A wheel step names a mark or a part that has no key | D4, D9 |
| The last row names a pick slot with no key | D9 |
| A movement key moves a picked block past its neighbor | D6 |
| A new block needs a second block | D6 |
| Arrange mode frames each pane | D3, D4 |
| Arrange mode dims the text of the panes | D11 |
| The mark of a pane shows in its center | D4 |
| A stack shows the mark of each block in its title row | D3, D4 |
| Each pane of arrange mode has a color | D5 |
| A click in arrange mode picks a block | D7 |
| A picked block shows arrows on each pane | D7 |
| A picked block shows a stack point on each other pane | D7 |
| A click on a touch point moves the picked block | D6, D7 |
| The touch point under the mouse lights | D7, D11 |
| A border moves in arrange mode | D8 |
| The start of arrange mode ends a drag of a border | D8 |
| The last row of arrange mode names the state and its keys | D9 |
| The last row shows the undo, the list of blocks and a refused change | D9 |
| The last row of arrange mode fits the screen | D9 |
| A click on the last row runs its entry | D9 |
| Arrange mode has theme parts | D11 |
| An arrange part adds to the style under it | D11 |
| The built-in styles of the arrange parts | D11 |
| An arrange keymap with no key to leave the mode is refused | D10 |

## Reuse

- The overlay model `crates/mu-tui/src/arrange_view.rs` (new) follows the pure geometry functions of `crates/mu-tui/src/geometry.rs`, which the draw and the mouse both read for a title row.
- The frame uses the widget `Block` of ratatui, as `list_frame` does in `crates/mu-tui/src/view.rs`.
- The large mark uses the crate `tui-big-text`, added to `Cargo.toml`, to `crates/mu-tui/Cargo.toml` and to the row of `mu-tui` in `ALLOWED_CRATES` of `crates/mu-cli/tests/workspace_boundary.rs`.
- The first key of an entry uses `first_key` of `crates/mu-tui/src/arrange.rs`, which gets the wheel step for the mark and for the last row.
- The width of a mark uses `unicode-width` through `crates/mu-tui/src/width.rs`.
- The move past a neighbor uses `Place::Beside` of `crates/mu-config/src/layout/step.rs` and the areas of `Solved` in `crates/mu-config/src/layout/solve.rs`.
- The landing area uses `drop_at` and `drop_area` of `crates/mu-tui/src/arrange.rs`.
- The drag of a border in the mode uses the drag of `crates/mu-tui/src/model/edits.rs` and `drag_left` and `release_left` of `crates/mu-tui/src/update.rs`.
- The new parts follow the parts of a modal in `crates/mu-config/src/theme.rs`, and the styles that add to another style follow `modal-match` in `crates/mu-tui/src/theme.rs`.
- The warning of D10 uses `Model::say` of `crates/mu-tui/src/model.rs`, and the keymap of `crates/mu-tui/src/model/keys.rs`.
- The tests follow `crates/mu-tui/tests/arrange.rs` and the helpers of `crates/mu-tui/tests/support/mod.rs`.

## Invariants

- I1: A click acts on the element that the screen shows in the clicked cell. Enforced: `crates/mu-tui/src/arrange_view.rs` (new). Test: `a_click_on_each_shown_point_acts_on_it` in `crates/mu-tui/tests/arrange.rs`, a property test over the screen sizes, the built-in layouts and the picks.
- I2: The overlay of a pane writes no cell outside the area of that pane. Enforced: `crates/mu-tui/src/arrange_view.rs` (new). Test: `the_overlay_stays_inside_each_pane` in `crates/mu-tui/tests/arrange.rs`, a property test over the built-in layouts and screen sizes.
- I3: No pane moves or changes its size at the start or at the end of the mode with no change. Enforced: `crates/mu-tui/src/view.rs`. Test: `the_frame_of_the_output` in `crates/mu-tui/tests/arrange.rs`.
- I4: A pick slot is a number from 1 to `PICK_SLOTS`. Enforced: `crates/mu-tui/src/arrange.rs`. Test: `a_slot_is_in_its_range` in `crates/mu-tui/src/arrange.rs` and `the_count_of_the_pick_slots_is_the_count_of_the_pick_entries` in `crates/mu-tui/tests/keymap.rs`.
- I5: The arrange keymap in use always has a key or a wheel step for `arrange-save`, `arrange-cancel` or `client-quit`. Enforced: `crates/mu-tui/src/config.rs`. Test: `no_key_leaves_the_mode` in `crates/mu-cli/tests/client.rs`.
- I6: No drag of a border is on across the start or the end of the mode. Enforced: `crates/mu-tui/src/arrange.rs`. Test: `the_old_layout_does_not_come_back`, `enter_during_a_drag` and `esc_during_a_drag` in `crates/mu-tui/tests/arrange.rs`.
- I7: In the mode, only `arrange-save` asks the server for a save. Enforced: `crates/mu-tui/src/arrange.rs`. Test: `a_drag_of_a_divider_in_the_mode` in `crates/mu-tui/tests/arrange.rs`.
- I8: The built-in theme sets no background color for an arrange part. Enforced: `crates/mu-config/src/theme.rs`. Test: `no_background_in_arrange_mode` in `crates/mu-cli/tests/client.rs`.
- I9: If the label of the last row and its parts of `arrange-save` and `arrange-cancel` fit the screen, the parts of the row fit the screen, and the fit drops the fewest parts. Enforced: `crates/mu-tui/src/arrange_view.rs` (new). Test: `the_last_row_fits_each_width` in `crates/mu-tui/tests/arrange.rs`, a property test over the widths from `MIN_COLUMNS`, the forms of the row and block ids of up to `ID_MAX` characters, which reads the parts of the `Overlay` and not the cells of the buffer.

## Not covered

- A terminal that draws an arrow, the stack point or a frame character two cells wide. The client cannot ask the terminal for the width of one character, and the chrome has the same limit.
- A screen so narrow that the label and the parts of save and cancel do not fit. The row is then cut at the edge of the screen, as each row of the chrome is.
- A pane with no frame and under 18 columns shows no arrow, and a pane with no room for it shows no stack point. The keys and a drag still move a block onto that pane.
- A badge wider than its pane is cut at the edge of the pane.
- A block of a stack that leaves its stack to the side of its own pane with one key. The player names a second block of that stack, or drags the block.
- A click on a pane while the list of `arrange-add` shows. The delta spec gives it no result, and the code keeps what a mark key does there today: the row says that the block is not in the list.
- A drag of text that is on at the start of the mode. Only the drag of a border made the defect of the issue, and a drag of text holds no layout.
- A key during a drag of a block. The mode keeps what it does today.
- The colors of two panes that do not touch can be the same from the seventh pane on.
- A terminal with 16 colors or with none. The owner set 256 colors as the least that the client supports, and a task writes that into the docs.
