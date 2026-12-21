# Proposal

## Why

Arrange mode works, but it is hard to read and hard to drive. Each block shows only a small letter in its corner, no color separates the panes or the picked pane, the arrow keys move a block, and the mouse can only drag one block onto another. #726 tracks this change.

The file `explore.md` of this change holds the facts, the options and the choices of the owner.

## What Changes

- In arrange mode, each pane shows a frame in a color of its own, the text of the pane dims, and the mark of the pane shows in its center.
- If the pane has the room, the mark is a large letter of 8 by 4 cells. A smaller pane shows a bold reversed badge.
- Six new theme parts give the colors of the panes. If another color is free, a pane never has the color of a pane that touches it.
- The picked pane has a heavy frame and a reversed mark. The second block has a double frame.
- The keys `h`, `j`, `k` and `l` move a block. The arrow keys stay bound to the same entries as a second key.
- The marks skip the letters `h`, `j`, `k` and `l`. The 22 other letters are the default marks. A layout holds at most 14 blocks, so each block has a mark.
- With one block picked, a movement key moves that block past its neighbor on that side. With a second block picked, it places the first block on that side of the second, as before.
- A click picks a block. After a pick, each pane shows touch points: an arrow on each side and a stack point. A click on one moves or stacks the picked block.
- A border moves in arrange mode, as it does outside the mode. The change is one step of the undo list of the mode.
- A click on a part of the last row runs the entry of that part.
- The last row has a style, a shorter text, and a part for undo. It fits a screen of 80 columns, and it drops parts on a narrower screen.
- If a drag of a border is on at the start of the mode, the drag ends first, as a release ends it.
- A `[keys.arrange]` table that leaves no key to leave the mode is refused, and the mode uses its default keys.
- The crate `tui-big-text` draws the large letter.

What you notice:

- The default marks are `a b c d e f g i m n o p q r s t u v w x y z`. The mark of slot 8 was `H` and is now `I`, and each later mark moved too.
- `h` runs `arrange-left`, `j` runs `arrange-below`, `k` runs `arrange-above` and `l` runs `arrange-right`. Up, Down, Left and Right still run them, but the last row and the guides name only `h`, `j`, `k` and `l`.
- No entry is new, renamed or removed. The mode keeps its 26 pick entries, and `arrange-pick-23` to `arrange-pick-26` have no default key.
- `e`, then `h` moves the block `E` to the left of its neighbor: two keys, where the mode needed three. With no pane on that side, the layout stays and the last row says so.
- If two panes touch the picked pane on one side, the move goes past the one with the longer shared edge.
- A pane under 3 rows or under 5 columns shows a badge and no frame. A framed pane of at least 6 rows, with 8 columns for each character of its mark and 4 more, shows the large mark. A mark with a character that is not printable ASCII is always a badge.
- The badge of the picked block has `┃` on each side, and the badge of the second block has `║`. So a pane of one row shows its state too.
- In a stack, the large mark is the mark of the block in front. The title row shows each mark before the id of its block.
- The colors are six parts, `arrange-pane-1` to `arrange-pane-6`: blue, yellow, magenta, green, cyan and red of the built-in palette. The seventh pane takes the first color again. If it touches a pane of that color, it takes the next free one.
- Eight more parts style the mode: `arrange-badge`, `arrange-picked`, `arrange-content`, `arrange-drop`, `arrange-touch`, `arrange-touch-active`, `arrange-row` and `arrange-key`. A layer can change each one in `[theme]`.
- No part sets a background color. A reversed mark uses the attribute `reverse`.
- The touch points are `◀`, `▲`, `▶` and `▼` at the middle of the sides of a frame, and `◆` right of the mark. A pane with no frame and at least 18 columns shows its arrows in its first row. They show after a pick, with no move of the mouse.
- A click on a point, or on a cell beside it in its row, acts on the point. A cell beside two points acts on neither.
- An arrow of the picked pane shows only on a side with a neighbor.
- A click on another pane, off its points, picks that pane instead. A click on the picked pane drops the pick.
- The point under the mouse lights, and the part where the block lands shows, as during a drag.
- The last row reads ` ARRANGE  mark pick · + add · enter save · esc cancel` with no pick. After the first change it also holds `ctrl+z undo`. With a pick it reads ` C notices  h/j/k/l move · mark onto · </> size · - hide · esc drop`.
- The row shows a plain `plus` key as `+`. On a narrow screen it drops parts, but never the parts of save and of cancel.
- With one new block picked from the list of `arrange-add`, a movement key needs a second block, as before.
- A resize by a drag in the mode saves nothing before Enter, and Esc takes it back with the rest.
- If you start the mode during a drag of a border, the size on the screen stays and is saved, and Esc in the mode returns to that size.
- If no key and no wheel step of the arrange keymap runs `arrange-save`, `arrange-cancel` or `client-quit`, the client refuses each binding of `[keys.arrange]`. A warning notice names the table and the three entries, and each default key of the mode applies. The layer stays good, because only the client knows the default keys.
- A block whose slot has no key shows its frame and no mark. A click still picks it, and the last row names the first pick entry with no key.
- A part of the last row, or a mark, whose entry has only a wheel step shows the name of that step, such as `wheel-up`.
- A saved `[keys.arrange]` table keeps its meaning: a binding of a key still replaces the default of that key. A table with `"h" = "none"` now turns off `arrange-left` on `h`, and not the pick of slot 8.
- Not tested: a terminal that draws the arrows or the frame characters two cells wide. The rules of the chrome have the same limit.

Not in this change:

- A step to 16 colors and `NO_COLOR`. The owner set 256 colors as the least that the client supports, and the docs state that with this change.
- The help in arrange mode, and the keys of `[keys.arrange]` in the help for `editor-undo` and `client-quit` (#276).
- The wheel items of #275 and #276 that are about the completion and the pose editor, and the rename of `is_modal` (#275).
- A click on a world tab outside the mode (#450).
- A swap of two blocks, an animation, named themes, a new entry, and a migration of `[keys.arrange]`, which no stored value needs.
- Digits as marks. The explore record first chose them for 32 pick slots, on a wrong count of the blocks of a layout.

Issues that the change closes: #272, #273, #274 and #608. It covers one item of #275 (a pick slot is a number in a fixed range, and the count of the slots has one place) and one item of #276 (the last row and the marks for a binding of a wheel step alone). Those two issues stay open for their other items.

Where the change differs from the field:

- tmux `display-panes` shows one color for the active pane and one for the others. This change gives each pane a color and a frame, because the owner asked for colors that separate the panes.
- WezTerm orders its pane labels by the home row. The marks here stay in the order of the alphabet, as before, and only leave out the movement keys.
- The move mode of Zellij binds `h`, `j`, `k`, `l` and the arrow keys, as this change does. Zellij has no second pane to name, and this mode keeps it for a move to a far pane.
- i3 and VS Code show where a dragged pane lands only during a drag. Here the touch points also show with no drag, so a click does the same as a drag.

Docs pages that change:

- `docs/src/content/docs/guides/layouts.md`: the part "Arrange mode".
- `docs/src/content/docs/guides/client.md`: the theme parts, the keys of arrange mode, the table of the default keys, and the least color depth of 256 colors.
- `docs/src/content/docs/decisions/client-chrome.md`: 256 colors as the least that the client supports.
- `docs/src/content/docs/guides/commands.md`: the default keys in the rows of the arrange entries.
- `docs/src/content/docs/glossary.md`: the new terms "mark" and "touch point".
- `docs/src/content/docs/contributing/tui-style.md`: the overlay of arrange mode and its parts.
- `docs/src/content/docs/architecture/terminal-client.mdx`: the mouse in arrange mode.
- `docs/src/content/docs/decisions/command-names.md` does not change, because no entry is renamed and no noun or verb is new. The dictionary of the commands in code gets no new word: `arrange` and `pick` are in it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layout-editing`: the marks, the frame and the colors of arrange mode, the movement keys, the move past a neighbor, the pick slots, the clicks and the touch points, the drag of a border in the mode, the last row, and the start of the mode during a drag.
- `client-theme`: the fourteen theme parts of arrange mode and their built-in values.
- `client-config`: an arrange keymap with no key to leave the mode.

## Impact

- `crates/mu-tui`: `arrange.rs`, a new `arrange_view.rs`, `view.rs`, `keymap.rs`, `registry.rs`, `update.rs`, `config.rs`, `model/edits.rs`, and the tests `tests/arrange.rs`, `tests/keymap.rs` and `tests/app.rs`.
- `crates/mu-config`: `theme.rs` (the parts), `entries.rs` (the count of the pick slots), and their tests.
- `crates/mu-cli`: tests in `tests/client.rs` and `tests/config_store.rs`.
- `Cargo.toml`: the crate `tui-big-text` in `[workspace.dependencies]`, with its crates `font8x8`, `derive_builder` and `darling`.
- No change of the API, of the journal, of a layout file or of the format of a client layer. `mu migrate` gets no step.
- A change note for the new look, the new keys and the new marks.
