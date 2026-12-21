---
name: arrange-mode
mode: full
status: adopted
recall: done
---
# Exploration: arrange-mode

## Problem

Question: How does arrange mode of the terminal client become a clear, visual mode that the keys of the home row and the mouse can both drive (issue #726)?

Why: The owner finds arrange mode hard to read and hard to drive. Each block shows only a small reversed letter in its corner, no color separates the panes or the picked pane, the arrow keys move a block, and the mouse can only drag a block onto another.

If nothing is done: Arrange mode stays as it is. It works, but a player does not see which pane a letter names or what is picked, and the follow-ups under #341 and #608 stay open.

- K1: Each style comes from a part of the table `[theme]`, and a draw function sets no color of its own (contributing/tui-style.md).
- K2: The built-in theme sets no background color, and nothing but the cursor blinks (contributing/tui-style.md, engram 06s3w93rj1).
- K3: Each key of the mode stays configurable in `[keys.arrange]`, and the guide, the default keymap and the configuration stay in step (engram dar7tme9ye, 4azqghc43d).
- K4: An entry name is a noun, a verb and an optional detail, and the dictionary in code checks it (decisions/command-names.md).
- K5: A change to the format of stored data ships a migration through `mu migrate` (rule emdksk4pxe). A saved `[keys.arrange]` table must keep its meaning.
- K6: Before a new widget or pattern, use an open-source one that fits (rule 5rk42v8qs1).
- K7: A cell test and an `insta` snapshot prove each new element of the chrome, never a screenshot (contributing/tui-style.md, engram z8p1n1f336).
- K8: `mu-tui` does not depend on `mu-core`, and a third-party crate enters through `[workspace.dependencies]` (the context of the OpenSpec configuration).
- K10: The terminal always has 256 colors or more. The owner said so in this exploration, so the mode needs no step to 16 colors and no monochrome form.
- K9: Pages under `docs/` name no issue (rule xd1vy27jtn), and the repository holds no real player name or game text.

## Parts

- The keys: the movement keys, the pick marks and their slots, and the refusal of a keymap with no key to leave the mode.
- The look: the highlight of each pane, the centered mark, the colors and their theme parts, and the last row.
- The mouse: a click that picks, the touch points, the drag of a block, and the drag of a border in the mode.
- The stored keys: what a saved `[keys.arrange]` table means after the defaults change.
- The follow-ups: #272, #273, #274, #275, #276 and #608.
- The documents: the guides of the layouts, the client and the commands, the style page, and the spec `layout-editing`.

## Facts

| id | fact | source |
|---|---|---|
| F1 | The default arrange keymap binds `a` to `z` to `arrange-pick-1` to `arrange-pick-26`, the four arrow keys to `arrange-above`, `-below`, `-left` and `-right`, `=`, `>`, `<`, `-` and `+`, Enter, Esc, Ctrl+Z, Ctrl+C and Ctrl+D. | crates/mu-tui/src/keymap.rs (`Keymap::arrange`) |
| F2 | A move takes three keys: a pick, a second pick, then a direction or `arrange-stack`. With one pick, a direction key does nothing. | crates/mu-tui/src/arrange.rs (`Arrange::pick`, `Arrange::place`) |
| F3 | The mark of a pane is the uppercase key names of its blocks, joined with no separator, reversed, on the first cells of the pane. Its width counts bytes. The style is set in the draw function, not in the theme. | crates/mu-tui/src/view.rs (`draw_arrange`), crates/mu-tui/src/arrange.rs (`marks`) |
| F4 | The last row is plain text with no style, about 95 characters with the default keys. A part whose entries have only a wheel binding drops out. | crates/mu-tui/src/arrange.rs (`keys_row`, `first_key`), issue #273, issue #276 |
| F5 | In arrange mode the mouse only drags a block onto another: the outer third of a side places it there, and the middle stacks. No border is active, and a press never picks. | crates/mu-tui/src/arrange.rs (`arrange_mouse`, `drop_at`), crates/mu-tui/src/view.rs (`active_line`) |
| F6 | The client turns on mouse capture at its start, with a report of each move and no setting to turn it off. Outside the mode, the cell of the mouse lights the rule under it. | crates/mu-tui/src/screen.rs (mouse modes), crates/mu-tui/src/model/edits.rs (`hover`) |
| F7 | `Edits::start_arrange` does not end the drag of a border, so that drag outlives the mode (#608). | crates/mu-tui/src/model/edits.rs, issue #608 |
| F8 | The theme has 27 named parts in an enum, and each takes fg, bg, bold, dim, italic, underline and reverse. The built-in values are 24-bit colors of one palette. No part belongs to arrange mode. | crates/mu-config/src/theme.rs (`Part`, `Theme::builtin`) |
| F9 | The client knows two color levels: 24-bit, or the closest color of the 256-color table. It has no step to 16 colors and reads no `NO_COLOR`. | crates/mu-tui/src/theme.rs (`color`), crates/mu-tui/src/pane.rs (`anstyle_query::truecolor`) |
| F10 | A key name with `shift` and a lowercase letter, such as `shift+h`, is valid. A key with modifiers and no binding runs the binding of the plain key. | crates/mu-config/src/key.rs (`parse`), crates/mu-tui/src/keymap.rs (`Keymap::get`) |
| F11 | A layout holds at most 14 blocks: one `tabs`, eight `output`, four `editor` and one `statusline`. The layout rules refuse one more of a kind. The mode has 26 pick slots, and the list of `arrange-add` uses the slots after the blocks of the screen, so no slot above 14 is ever in use. | crates/mu-config/src/layout/block.rs (`BLOCKS`), crates/mu-config/src/layout/mod.rs (the check of `row.max`), crates/mu-tui/src/arrange.rs (`SLOTS`, `addable`) |
| F12 | A layer stores `[keys.arrange]` as pairs of a key name and an entry name, merged over the defaults. `mu migrate` runs named steps that edit a file with `toml_edit` and keep a copy. The step `command-names` already reads `[keys.arrange]`. | crates/mu-config/src/layer.rs, crates/mu-server/src/migrate.rs, crates/mu-server/src/migrate/command_names.rs |
| F13 | `Place` has `Beside { side, anchors }`, `At(Edge)` and `With`, and `Solved` gives the area of each pane and `pane_at`. So a move past a neighbor is a `Beside` of the pane on that side. | crates/mu-config/src/layout/step.rs, crates/mu-config/src/layout/solve.rs |
| F14 | The layout `default` has three panes of one row (tabs, editor, statusline) and one large output. | docs/src/content/docs/decisions/client-chrome.md |
| F15 | `arrange_key` and `arrange_entry` already cancel a quit that a key armed, so the first item of #275 is done. `is_modal` still has its old name, and the help reads one keymap for each entry. | crates/mu-tui/src/arrange.rs, crates/mu-tui/src/entry_view.rs |
| F16 | The workspace uses ratatui 0.30.2 from a fork, through `[patch.crates-io]`, with `ratatui-core` and `ratatui-widgets` from the same fork. | Cargo.toml |
| F17 | The released version is 0.1.0 and the workspace is at 0.2.0, so rule emdksk4pxe applies. | Cargo.toml, `git tag` |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A step of `mu migrate` can tell a table that relies on the default arrow keys from a table that does not | The step writes four bindings into each layer that has the table, also for a player who never used the arrow keys | broken | A layer holds only the bindings that the player wrote (F12, crates/mu-config/src/layer.rs), so no file says which default keys the player uses | none: no chosen option depends on it |
| A2 | A change of a default key with no change of the table format is outside rule emdksk4pxe | A player loses a key with no migration, against the rule | broken | The task of this session, in the words of the owner, says that a changed default key needs an alias or a migration for saved `[keys.arrange]` tables, and names the rule | none: no chosen option depends on it |
| A4 | The terminal shows 256 colors or more | Two panes can look the same, and only the mark and the frame tell them apart, which still works | accepted | The owner said in this exploration: "assume always a term capable of 256 colors or greater" | none: proposed at the close |
| A5 | The rule of the style page holds: a new element of the chrome gets a part of its own | The mode has more parts than a player needs, and a later change can drop one only with a step of `mu migrate` | tested | The page contributing/tui-style.md says "A new element of the chrome gets a new part and a built-in value for that part" | none: the docs page holds the rule |
| A6 | `tui-big-text` builds on the fork of ratatui that the workspace uses | The large mark needs a widget of the project | tested | With the crate at 0.8.10 in `[workspace.dependencies]` and in `mu-tui`, `cargo check -p mu-tui` finished, and `cargo tree -p mu-tui -i ratatui-core` showed one `ratatui-core`, the one of the fork. The files were put back | none: the plan holds the result |
| A3 | The most blocks of a layout stays under 23, the count of the letters that are left for the marks | Some blocks get no mark, and the mode says which slot has no key (C18) | tested | The sum of `max` in `BLOCKS` of crates/mu-config/src/layout/block.rs is 14, and crates/mu-config/src/layout/mod.rs refuses one more block of a kind | none: the code holds the limit |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How do the movement keys and the marks avoid a collision on `h`, `j`, `k` and `l`? | The marks skip those four letters. The letters of the marks are `a b c d e f g i m n o p q r s t u v w x y z`, and `h`, `j`, `k` and `l` run `arrange-left`, `arrange-below`, `arrange-above` and `arrange-right`. | operator | no | yes | yes |
| C2 | What does a movement key do with one block picked and no second block? | It moves the block past its neighbor on that side. With a second block picked, it places the first block on that side of the second, as before. With no neighbor on that side, nothing changes and the last row says so. The neighbor is the pane that shares the longest edge with the pane of the block on that side, and the pane of the lowest slot if two share the same length. | operator | no | yes | yes |
| C3 | What happens to the arrow keys, and to a saved `[keys.arrange]` table? | The arrow keys stay bound to the same four entries as a second key. The last row and the guides show only `h`, `j`, `k` and `l`. No entry is renamed, so no step of `mu migrate` is needed. | operator | yes | yes | yes |
| C4 | How many pick slots does the mode have? | 26, as before. The 22 letters of C1 are the default keys of the slots 1 to 22, and the slots 23 to 26 have no default key. A layout holds at most 14 blocks (F11), so each block has a mark. The change adds no entry and no digit key. The owner first chose 32 slots with the digits as marks, on a wrong fact of the agent, which said that a plan holds up to 32 blocks. | agent | no | yes | yes |
| C5 | What happens to the marks of the slots 8 and up, whose default letter changes? | Nothing is migrated. A saved binding of a pick entry still wins, the screen shows each mark, and a change note names the new letters. | agent | no | yes | yes |
| C6 | What is the highlight of a pane in the mode? | A frame in the color of the pane, drawn over the outer cells of the pane, with the text of the pane dimmed and the mark in the center. A pane under 3 rows or under 5 columns has no room for a frame, and shows a bold reversed badge in its color. The frame is an overlay, so no pane moves or changes its size. | agent | no | yes | yes |
| C7 | Where do the colors come from, and what shows the picked pane? | Six new theme parts, `arrange-pane-1` to `arrange-pane-6`, with built-in values of the palette of the theme. A pane takes the part of its slot in turn. If a pane that touches it already has that part, it takes the next part that no touching pane has, and if none is free it keeps the part of its turn. The picked pane has a heavy frame and a reversed mark, and the second block has a double frame, so color never carries the state alone. | agent | yes | yes | yes |
| C8 | What does the mode do in a terminal with 16 colors or none? | Nothing of its own. The client assumes a terminal of 256 colors or more, so the change adds no step to 16 colors, reads no `NO_COLOR`, and opens no issue for either. | operator | no | no | yes |
| C9 | How large is the mark, and how does a stack show its marks? | If the pane has at least 6 rows and 12 columns, the mark is a letter of 8 by 4 cells from the crate `tui-big-text`. A smaller pane shows the bold reversed badge. In a stack, the large letter is the mark of the block in front, and the title row shows each mark before the name of its block. | agent | no | yes | yes |
| C10 | What is the form of the last row? | Each key name takes the theme style of a key. The row has one form for no pick, one for a pick and one for a pick with a second block. With no pick it starts with the word `ARRANGE`, and with a pick it starts with the mark and the id of the pick. On a narrow screen it drops parts from the right. With no pick it always keeps the parts of save and cancel, and with a pick it always keeps the part of `arrange-cancel`. The pick part says `mark`, because the marks are letters and digits. | agent | no | yes | yes |
| C11 | What are the touch points of the mouse? | After a pick, each pane shows an arrow at the middle of each side of its frame, and each other pane shows a stack point right of its mark, so a pane of any height has one. The arrows are `◀`, `▲`, `▶` and `▼`, and the stack point is `◆`. A pane with no frame shows its arrows on its row, two at each end. An arrow of the picked pane moves it past its neighbor on that side. A side with no neighbor shows no arrow. An arrow of another pane places the picked block on that side of it, and the stack point stacks the two. The points show with no report of a mouse move. A move lights the point under the mouse and shows the part where the block lands. | operator | no | yes | yes |
| C12 | What does a click on a pane do? | With no pick, it picks the block in front of the pane, and a click on a name of a title row picks that block. With a pick, a click on another pane, off its points, picks that pane instead, and a click on the picked pane drops the pick. A press that moves onto another pane is still a drag of the block. | operator | no | yes | yes |
| C13 | Does a border move while the mode is on? | Yes. A press on a rule or on a title row resizes as outside the mode. The change is one step of the undo list of the mode, and only Enter saves it. The rule under the mouse lights as it does outside the mode. | operator | no | yes | yes |
| C14 | If a drag of a border is on at the start of the mode, what happens to it (#608)? | The start of the mode ends the drag as a release does: the size on the screen stays and is saved, and the mode starts from that layout. | operator | no | yes | yes |
| C15 | Do the parts of the last row act on a click? | Yes. A click on a part runs its entry, so the mouse alone can save, cancel, undo, hide and add. After the first change, the row shows a part for undo. In the list of `arrange-add`, a click on a name picks that block. | operator | no | yes | yes |
| C16 | Which other theme parts does the mode add? | `arrange-badge` and `arrange-picked` add to the part of the pane for a badge and for the picked mark. `arrange-content` adds to each cell of text under the mode. `arrange-drop` adds to the part where a block lands. `arrange-touch` and `arrange-touch-active` are the touch points. `arrange-row` and `arrange-key` are the last row and its key names. | agent | yes | no | yes |
| C17 | What does the mode do with a keymap that has no key to leave it (#272)? | The client refuses that keymap whole: the mode uses its default keys, and a warning notice names `[keys.arrange]` and the three entries that leave the mode. The defaults of the mode are in the client, so the client makes this check, and no layer becomes bad. | agent | no | yes | yes |
| C18 | What shows for a block whose slot has no key (#274)? | The pane shows its frame and no mark, a click still picks it, and the last row names the first pick entry with no key. A slot with only a wheel step shows the name of that step as its mark (#276). | agent | no | yes | yes |
| C19 | Which follow-ups does the change cover? | All of #272, #273, #274 and #608. Of #275, the item of `Pick(0)` and the count in three places. Of #276, the item of the last row and the marks with only a wheel step. The other items of #275 and #276, and #450, stay open. | agent | no | no | yes |
| C20 | What does the change leave out? | A step to 16 colors and `NO_COLOR`, the help in arrange mode, a swap of two blocks, an animation, named themes, and each new entry. The entry names of the mode stay as they are. | agent | no | no | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C3 | The arrow keys stay bound as a second key, and nothing is migrated | none | F12, P4 |
| C3 | The arrow keys lose their binding, and a step of `mu migrate` writes the four arrow bindings into each layer that has a `[keys.arrange]` table | A1 | F12 |
| C3 | The arrow keys lose their binding with no step, and a change note says so | A2 | F12 |
| C4 | 26 slots stay, with the 22 letters as the default keys of the slots 1 to 22 | A3 | F11 |
| C4 | 32 slots, with the digits as the keys of the slots 23 to 32 and six new entries | none | F11 |
| C7 | Six parts that the panes take in turn, with another part for a pane that touches one of the same part | A4 | F8, K10 |
| C7 | Two parts as in tmux: one for the picked pane and one for each other pane | none | P2 |
| C7 | Twelve parts, so that fewer panes share one | A4 | F8 |
| C16 | Eight added parts with the prefix `arrange-`, one for each element of the mode | A5 | F8, K1 |
| C16 | No added part: the mode reuses `rule-active`, `modal-key` and `modal-selected` | none | F8 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | An entry name in a value of `[keys.arrange]`, such as `arrange-left` or `arrange-pick-8` | The change renames no entry, so each stored value keeps its meaning. A later rename needs a step of `mu migrate`, as `command-names` did. | not supported: an entry belongs to one key context, and the server refuses an arrange entry in another table | A layer copied to another device keeps its meaning, because the entry names are the same on each device | The layers merge key by key, and the last layer wins. The change does not alter the merge | A table that a player deletes and writes again binds over the new defaults |
| N2 | A key name in a key of `[keys.arrange]`, such as `h` or `left` | The change renames no key name | not supported: a key name has no place to move to | The same as N1 | A stored binding of a key always beats the default of that key, so a saved `"h" = ...` keeps its entry | The same as N1 |
| N3 | A part name in `[theme]`, such as `rule-active` | The change renames no part. It adds parts, and a stored table that names none of them still loads | not supported: a part is a fixed name | The same as N1 | A layer changes only the fields that it names | A new table takes the new built-in values for each field that it does not set |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Draw one large letter in the cells of a terminal | adopt | "ratatui widget crate that renders large text with big block glyphs" | https://crates.io/crates/tui-big-text https://docs.rs/tui-big-text/latest/tui_big_text/enum.PixelSize.html | `tui-big-text` 0.8.10 is a widget of the ratatui organization, MIT or Apache-2.0, last release 2026-09-24, for ratatui 0.30 through `ratatui-core` 0.1. `PixelSize::HalfHeight` draws a glyph of 8 by 4 cells with the half blocks that each font has. A task checks that it builds on the fork of ratatui. |
| P2 | Show which key picks each pane, and what to draw in a small pane | borrow | the tmux manual of display-panes, its two color options, and its drawing of a pane that is too small for the large digits | https://github.com/tmux/tmux/blob/master/tmux.1 https://github.com/tmux/tmux/blob/db115c6b/cmd-display-panes.c | tmux draws a large digit in the center of each pane, in one color for the active pane and another for the others. A pane under 5 rows or too narrow gets the plain digit in its center. A click also picks. The two tiers and the two styles are the pattern. |
| P3 | Keep the pick labels off the movement keys | borrow | "wezterm PaneSelect key assignment documentation: alphabet labels" | https://wezterm.org/config/lua/keyassignment/PaneSelect.html https://github.com/wez/wezterm/blob/main/config/src/config.rs | WezTerm labels each pane from an alphabet, and its numeric alphabet leaves out vi motion keys on purpose ("vi motion keys are intentionally excluded from this alphabet"). A label set without the movement keys is a known answer. |
| P4 | Move a pane with the keys of the home row in a mode | borrow | "zellij pane mode and move mode keybindings hjkl move pane, resize mode" | https://github.com/zellij-org/zellij/blob/main/zellij-utils/assets/keybinds/default.kdl https://zellij.dev/documentation/keybindings-modes | The move mode of Zellij binds `h`, `j`, `k` and `l` and also the arrow keys to `MovePane` in that direction, with no second pane to name. Its resize mode uses `=`, `+` and `-`. |
| P5 | Show where a dragged pane lands, and give the mouse targets on the sides | borrow | "docking UI drop target indicators: directional drop zones shown while dragging a panel, i3 window move with mouse drop on edge" | https://i3wm.org/docs/userguide.html https://github.com/microsoft/vscode/blob/4c055a03/src/vs/workbench/browser/parts/editor/editorDropTarget.ts | i3 shows a drop indicator near the center (onto the container) or near an edge (as a sibling on that side), in the color of the focused window. VS Code splits a group into a middle part and four side parts. Both are the thirds that the mode has today, so the touch points mark the same parts. |

## Walkthrough

The layout holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, in a terminal of 80 columns and 24 rows.

1. The player presses Alt+L. The text of each pane dims. Each pane shows its color: `tabs` blue with the badge `A`, `main` yellow with a frame and a large `B`, `notices` magenta with a frame and a large `C`, `editor` green with the badge `D`, and `statusline` cyan with the badge `E`. The marks follow the screen from the top left. The last row reads ` ARRANGE  mark pick · + add · enter save · esc cancel`.
2. The player presses `c`. The frame of `notices` is heavy and its mark is reversed. Each pane shows its arrows, and each pane but `notices` shows a stack point. The last row reads ` C notices  h/j/k/l move · mark onto · </> size · - hide · esc drop`.
3. The player presses `h`. `notices` moves past `main`, so it is left of `main`. The pick ends, and the last row has a part `ctrl+z undo`.
4. The player clicks the pane of `tabs`. Its badge is reversed. The player moves the mouse onto the lower arrow of `main`. That arrow lights, and the lower third of `main` shows the landing style. The player clicks, and the tabs are below `main`.
5. The player presses the left button on the rule between `notices` and `main` and drags 5 columns to the right. The rule follows, in the style `rule-active`. The release saves nothing.
6. The marks follow the new screen: `notices` is `A`, `main` is `B`, `tabs` is `C`, `editor` is `D` and `statusline` is `E`. The player presses `d`, then `b`. The frame of `main` is double. The last row reads ` D editor → B main  h/j/k/l side · = stack · esc drop`. The player presses `=`. The layout rules refuse it, the layout stays, and the last row shows the reason in the style of a warning.
7. The player presses Esc, which drops the pick, and clicks `ctrl+z undo` in the last row. The rule goes back by 5 columns.
8. The player presses Enter. The mode ends, the frames and the marks go away, and the client asks the server for one save.

```text
 ◀ ▲  [alpha/aria]  beta/bryn   A   ▼ ▶
───────────────────────────────────────┬────────────────────
┏━━━━━━━━━━━━━━━━━▲━━━━━━━━━━━━━━━━━━━┓│┌────────▲─────────┐
┃                                     ┃││                  │
┃              █▀▀▀▄                  ┃││      ▄▀▀▀▄       │
◀              █▀▀▀▄                  ▶│◀      █           ▶
┃              █▄▄▄▀                  ┃││      ▀▄▄▄▀ ◆     │
┃                                     ┃││                  │
┗━━━━━━━━━━━━━━━━━▼━━━━━━━━━━━━━━━━━━━┛│└────────▼─────────┘
───────────────────────────────────────┴────────────────────
> draft text                    D  ◆
────────────────────────────────────────────────────────────
 alpha/aria  connected          E  ◆
 B main   h/j/k/l move · mark onto · </> size · - hide · esc drop
```

The picture shows `B` picked in a layout with `notices` on the right. The arrows of the panes of one row are left out, but the tabs show theirs.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | `tui-big-text` does not build on the fork of ratatui, or it brings a second `ratatui-core` | tested | A6: `cargo check -p mu-tui` finished with the crate, and the tree held one `ratatui-core`. Its new crates are `font8x8`, `derive_builder` and `darling`, and a task runs `cargo deny` on them |
| R2 | A saved `[keys.arrange]` table changes its meaning | designed-out | N1 and N2: no entry and no key name is renamed, a stored binding beats the default of its key, and the arrow keys keep their entries (C3). A table that binds `h`, `j`, `k` or `l` keeps its own entry for that key, and the arrow keys still move |
| R3 | A terminal draws an arrow or a frame character two cells wide | accepted | The rules of the chrome already use box characters of the same width class (decisions/client-chrome.md), and the client draws each of them into one cell. The owner accepted that chrome before this change |
| R4 | A move past a neighbor gives a plan that the layout rules refuse, or one that the player does not expect | designed-out | The move is one `Place::Beside` of the block in front of the neighbor, the same change that a drag to that side makes today (F13, F5). A refused change keeps the layout and shows its reason, and Ctrl+Z takes back a change |
| R5 | The frame hides text that the player needs while the mode is on | accepted | The mode is short, the frame is an overlay of the outer cells only, and tmux and Zellij draw over the content in their pane modes too (P2, P4). The owner chose the frame in round 2 |
| R6 | A click and the start of a drag are hard to tell apart | designed-out | A press and a release on one pane or on one point are a click, and a release on another pane is a drop, which is the rule of a title row outside the mode (crates/mu-tui/src/model/edits.rs, `Release::Click`) |
| R7 | The change is large for one pull request | accepted | The tasks are in groups that each build and pass, so the work can go in a stack of pull requests. The owner asked for an ambitious change |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C1 to C20, the options of C3, C4, C7 and C16, N1 to N3, crates/mu-tui/src/arrange.rs | none |
| old-data | N1, N2, N3, R2, F12, a table that binds each letter by hand, a table with `"h" = "none"`, crates/mu-server/src/migrate/command_names.rs | none |
| evidence | A3 to A6, R1 to R7, the answers of the owner in the three rounds against C1 to C4, C8 and C11 to C15, and F11 against crates/mu-config/src/layout/block.rs and crates/mu-config/src/layout/mod.rs | O3 |
| cells | the columns hard and notice of C1 to C20 | none |
| undecided | the eight steps and the picture of the walkthrough, the six parts, R1 to R7 | O2 |
| unasked | C4, C13, C15, C16 and C18 against the ask of issue #726 | none |
| prior-art | P1 to P5 and the text of each source | none |
| contradiction | K1 to K10 against C1 to C20, C17 against issue #272, C10 against the walkthrough | O1 |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C17 | The first answer of C17 put Esc back on `arrange-cancel`. A player who bound Esc to another entry then loses that one binding with the rest kept, and issue #272 asks to refuse the keymap, not to change one key of it. | fixed | C17 now refuses the keymap whole and uses the default keys, as issue #272 proposes | no |
| O2 | C10 | C10 said that the row always keeps the parts of save and cancel, but the row of a pick in the walkthrough has no save part. A builder then cannot make both true. | fixed | C10 now names what each form keeps: save and cancel with no pick, and the part of `arrange-cancel` with a pick | no |
| O3 | C4 | F11 said that a plan holds up to 32 blocks, and C4 added the digits as marks and six entries for the slots 27 to 32. The layout rules cap each kind of block, so a layout holds at most 14 blocks, and a builder who follows C4 builds six entries that no block can use. The work on the proposal found this. | fixed | F11, A3 and C4 now give the count of 14. The mode keeps its 26 slots, and the change adds no entry and no digit key | yes |

## Not yet specified

None.
