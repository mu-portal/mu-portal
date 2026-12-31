---
name: arrange-omit
mode: short
status: adopted
recall: done
---
# Exploration: arrange-omit

## Problem

Question: how does a player see and set in arrange mode what a pane leaves out?

Why: arrange mode sets only `show`. A player who adds a pane for one stream still gets its lines in `main`, and has to leave the mode and learn `/output-set`.

If nothing is done: the player uses `/output-set <block> omit <patterns>` outside the mode.

- K1: the field `omit`, its file format, the API, the verb and the command exist and stay as they are.
- K2: arrange mode gets one new key, and no other default key moves.
- K3: the spec `client-layout` already gives one warning for each stream and world when a line shows in no output, except for a quiet stream.

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A3 | A page line and a channel line of a built-in game type are also in the stream `main` | A list of streams with no pane of their own would equal the list of unseen lines | tested | `crates/mu-core/src/world/types/*.toml` | none: a fact of the code |
| A1 | No default key of the arrange context is `/` | Another key is needed | tested | `default-keys.toml` and the requirement "The default keys of arrange mode" | none: a fact of the code |
| A2 | A new part of 7 columns makes the row of a picked output drop `hide` at 80 columns, if the drop order stays | No change of the last row is noticed | tested | The row of the scenario "The row of a pick" has 74 columns, the new part adds 10, and `fit` in `arrange_view.rs` drops the last part that can go | none: a fact of the code |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How does the mode show what the picked pane leaves out? | The picked output pane shows both lists under its mark | operator | no | yes | yes |
| C2 | What does the mode say about a stream that no pane shows? | A line in arrange mode lists such streams, and a key or a click opens a box with all of them | operator | no | yes | yes |
| C3 | Which part of the last row goes first at 80 columns? | `- hide` comes before `</> size`, so `size` drops | operator | no | yes | yes |
| C4 | Which key edits the leave-out list? | `;`. The operator refused `/`, and `-` already hides | operator | no | yes | yes |
| C5 | Where is the line of unshown streams? | A row of its own above the key hints, only while it has something to list. The panes get one row shorter | operator | no | yes | yes |
| C6 | Which streams does it list? | Each stream that the warning would name for a line that the client saw, or for a plain name of an `omit` list, in the current world, with no quiet stream. It shows the names that fit, then `+N`. It replaces a message after Enter | operator | no | yes | yes |
| C7 | What opens the box of all of them? | The key `'` or a click on the row. The box only lists, and Esc closes it and keeps the mode | operator | no | yes | yes |
| C8 | What are the two entries named? | `arrange-omit` and `arrange-list-unshown` | agent | no | yes | yes |
| C9 | What do the new texts say? | In the pane: `shows <patterns>` and `omits <patterns>`. In the last row: `; omits`. In the row above it: `No pane shows: <names> +N` and `' list`. In the box, titled `not shown`: one line for each stream with `<pane> omits it` or `no pane shows it` | agent | no | yes | yes |
| C10 | What if the list is empty? | The key of the box says `each stream shows in a pane` in the last row, and no box opens | agent | no | yes | yes |
| C11 | How many seen sets of streams does the client keep for the list? | The last 256 pairs of a world and a set of streams | agent | no | yes | yes |
| C12 | What stays out? | No change of the file, the API, the verb or `/output-set`, and no edit from the box | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The field `omit` is in the layout file today |
| adds | no | A second kind of the existing text line of arrange mode |
| hard | no | A key, a label and a message can change later with no stored data |
| visible | yes | A new key, a new part of the last row and new text |
| breaks | no | No key moves and no command changes |

## Walkthrough

A player adds a pane for pages in arrange mode, then stops the pages in `main`.

1. Alt+L, `+`, the mark of the new output, the mark of `main`, `l`. The player names it `pages` with `,`.
2. The player picks `main` and presses `;`. The last row holds `OMIT main`. The player types `pages` and presses Enter. A page line is in `pages` and `main`, the pane `pages` shows it, and no row appears above the key hints.
3. The player picks `main`. Under its mark stand `shows main notices` and `omits pages`.
4. The player omits `chan-public` from `main` too, with no pane for it. A row appears above the key hints:

```
 No pane shows: chan-public   ' list
 ARRANGE default  mark pick · + add · ctrl+z undo · w save as · ctrl+s save · esc cancel
```

5. The player presses `'`. A box titled `not shown` holds `chan-public  main omits it`. Esc closes it.
6. Ctrl+S saves.

## Attack

| check | looked at | found |
|---|---|---|
| premise | C6, A3, `route` in `state.rs`, `Layout::unshown` | none |
| old-data | K1, the stored names trigger: no stored data changes | none |
| evidence | A1, A2, A3 and the answers of the operator in the conversation | none |
| cells | C1 to C12: a key, a text and a limit of memory can change later | none |
| undecided | the walkthrough, C5, C7, C10 | none |
| unasked | C7: the operator asked for the box | none |
| prior-art | the trigger `adds` is no, so no verdict exists | none |
| contradiction | C2, C6, K3 | none |

## Objections

None.

## Not yet specified

None.
