---
name: block-names
mode: full
status: adopted
recall: done
---
# Exploration: block-names

## Problem

Question: How does a player give a block a name and say what it shows, in arrange mode, in the client and in `mu layout`?

Why: arrange mode names new outputs itself (`main-2`), has no rename, and a new output is empty until the player learns `/output-set` and the stream names (issue #740).

If nothing is done: a rename means hide, place again and set the table again, which loses the lines, and a line that anchors on the old name makes `/plan-edit` refuse.

- K1: command names follow noun then verb (decision page Command names).
- K2: every key is configurable through `[keys.arrange]` (engram dar7tme9ye).
- K3: nothing saves in arrange mode before the mode is left with `arrange-save`.

## Parts

- A rename in arrange mode
- A rename command in the client and in `mu layout`
- A way to set what a pane shows in arrange mode

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | Default pick marks are a to z without h j k l. The mode also uses h j k l, =, <, >, -, +, Ctrl+Z, Enter, Esc | docs/src/content/docs/guides/layouts.md |
| F2 | A new block of arrange mode takes the first free id of `output`: main, main-2, ... | crates/mu-tui/src/arrange.rs `addable` |
| F3 | An output with no `show` shows the stream of its id; `main` also shows notices | crates/mu-config/src/layout/table.rs `takes` |
| F4 | A table of an id that no line places stays in the layout and has no effect | docs/src/content/docs/guides/layouts.md |
| F5 | A pane of lines is keyed by owner, block id and tab, so a new id starts empty | crates/mu-model/src/edge.rs `PaneKey` |
| F6 | The client has no list of the line rules; each line carries its stream names | crates/mu-model/src/state.rs `route`, crates/mu-proto/proto/mu/v1/portal.proto |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A client can move the lines of a pane to another id and back | A rename empties the pane, or an undo does | tested | `Panes` in crates/mu-model/src/state/lines.rs holds a map from `PaneKey` to the pane, so a new key for a pane moves its lines | none: a code fact |
| A2 | One save renames at most one block | Comparing layouts guesses wrong | broken | Arrange mode saves once for all its changes (K3) | none: the option was dropped |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which keys rename and set streams in arrange mode, and how does typed text work? | `,` names the picked block and `.` sets what it shows. While the text line is open each key is text, Enter accepts and stays in the mode, Esc closes only the text line, Ctrl+Z takes the change back. A placed new block stays picked | operator | no | yes | yes |
| C2 | How does a player find the streams? | The `.` line lists the streams of the lines seen so far, Tab completes, any pattern can be typed. No new API call | operator | no | yes | yes |
| C3 | What does a rename keep on an output with no `show`? | A name that mu gave (main-2) follows the new name. A name that the player chose keeps its streams: mu writes `show` with the old name | operator | yes | yes | yes |
| C4 | Which length of exploration? | Full | operator | no | no | yes |
| C5 | What happens with a taken or invalid name, and with `main`? | The rule of a block id applies. A bad or taken name changes nothing, shows the reason and leaves the text line open. `main` can be renamed to and away from, the layout rules refuse bad results, and a renamed `main` gets `show = ["main", "notices"]` | operator | no | yes | yes |
| C6 | What happens with a leftover table under the new name? | A block with no settings takes it. A block with its own settings wins and replaces it. A notice says which | operator | no | yes | yes |
| C7 | Which blocks can be renamed? | Every block. An editor keeps its text and the input focus. `.` works on outputs only | operator | no | yes | yes |
| C8 | Do the lines and tabs stay, also on other clients? | Yes, on every attached client (C9 says how) | operator | no | yes | yes |
| C9 | How does another client learn of a rename? | The save carries a list of renames, and the server passes it to each client with the new layout. Nothing new is stored. A layout file edited by hand moves no lines | operator | yes | yes | yes |
| C10 | What are the command and entry names? | `/block-rename <id> <name>`, `mu layout block-rename <layout> <id> <name>`, entries `arrange-rename` and `arrange-show` | operator | no | yes | yes |
| C11 | What does a rename change? | The id and each anchor that names it, in place, in one layout. No stream and no line rule | operator | no | yes | yes |
| C12 | What does the `.` line hold? | It starts with the current `show`. An empty text gives the default. `omit`, `worlds` and `group` stay with `/output-set` | operator | no | yes | yes |
| C13 | Can a hidden block be renamed? | No, only a block on the screen | operator | no | yes | yes |
| C14 | Which key saves in arrange mode? | Ctrl+S is the default of `arrange-save`. Enter only accepts a text line, and outside one the last row says that Ctrl+S saves | operator | no | yes | yes |
| C15 | What names the layout in arrange mode? | The last row shows the name. `w` asks for a new name, saves as `/layout-save` does and leaves the mode. `w` picks no pane, so 21 letters pick panes | operator | no | yes | yes |
| C16 | Are rename and delete of a saved layout in this change? | No | operator | no | yes | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C3 | Follow a name mu gave, else write `show` with the old name | none | F2, F3 |
| C3 | Never write `show`: what the pane shows follows its name | none | F3 |
| C3 | Always write `show` with the old name | none | F3 |
| C9 | The save carries the renames | none | F5 |
| C9 | Each client compares the old and the new layout | A2 | F5 |

## Stored names

<!-- N1, N2 -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | Block id in a layout file (`place` lines, anchors, `[outputs.<id>]`) | This change: line, anchors and table move to the new id | A moved block keeps its id | `/layout-save` copies ids and tables | A rename onto a leftover table follows C6 | A block placed again under a hidden id takes its table |
| N2 | Layout name (file name, `layout`, `[world-layouts]`) | not supported: C16 | not supported: a file has one place | `/layout-save` and `w` copy the layout and set the choice | not supported: a save over a taken name replaces it only when asked twice | not supported: a removed file is not made again by a save |

## Prior art

<!-- P1 -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Renaming a part of the screen from a key, in a terminal program | borrow | tmux manual rename-window | https://man.openbsd.org/tmux.1 | The key `,` and a prompt that starts with the current name. The text line itself reuses the editor of mu |

## Walkthrough

- `/arrange-start`. The last row reads `ARRANGE default  mark pick · + add · w save as · ctrl+s save · esc cancel`.
- `+`, the mark of `output`, the mark of `main`, `l`. A pane `main-2` shows to the right and stays picked.
- `,`. The last row reads `NAME main-2 → ▏  enter ok · esc back`. Type `channels`, Enter.
- `.`. The last row reads `SHOWS channels → ▏  seen: chan-public chan-ooc pages · tab fills`. Type `chan-*`, Enter.
- Ctrl+S. The client saves the layout under the name of the device, because `default` is built in. A second client of that layout gets the new pane.
- Later `/block-rename channels comms`. The pane keeps its lines on each client.

## Risks

<!-- R1 -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | The server refuses the save, or Esc or undo takes a rename back, after the client moved the lines | designed-out | The client moves the lines back when the old layout returns |
| R2 | Another layout of the same client still places the old id, and the panes are shared by id | designed-out | The client moves only the lines of the worlds whose layout renamed the block |
| R3 | A player presses Enter to save, as before | accepted | C14: the last row says that Ctrl+S saves |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C3, C8, C9, F5, N1 | O1 |
| old-data | N1, C3: no file changes until a player renames | none |
| evidence | each choice against the replies of the operator | none |
| cells | C9 to C16 | none |
| undecided | the walkthrough, the parts, R1 to R3 | none |
| unasked | C14 to C16 come from the question of the operator | none |
| prior-art | P1 | none |
| contradiction | C1 said Enter saves a second time, C14 replaces that | O2 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C9 | A client that compares two layouts loses lines when one save holds two renames | fixed | C9: the save carries the renames | yes |
| O2 | C1 | C1 and C14 differ on Enter | fixed | C14 is later and wins for save | yes |

## Not yet specified

None.

