---
name: optional-main
mode: short
status: adopted
recall: done
---
# Exploration: optional-main

## Problem

Question: How can a layout leave out the output `main`, so that a second client of the same person is a screen that shows only side streams?

Why: Each layout must hold `main`. A second `mu client --device side` beside the first client wants to show only the pages and the channels, and the check of `mu-config` refuses its layout on the server and in the client.

If nothing is done: A second screen must hold `main`, so it shows the same lines as the first screen, and the work toward several surfaces (#543, #542) builds on a rule that each screen has one main window.

- K1: The terminal client and the later Mac app use one interface of the client core. A screen rule goes to `mu-model`, and the scroll position, the selection, the typed text and the drawing stay in the client (engram k8z6psssy9).
- K2: A trait exists only at a seam with more than one shipped implementation. The test `workspace_boundary.rs` holds the edges between the crates (engram 214xs8c1cy).
- K3: Each change to the format of stored data ships a migration (rule emdksk4pxe). This change must add no field and must only make a rule less strict.
- K4: The proposal of 2026-12-20 is decided in its parts "What Changes" and "Not in this change". The table of `main` still cannot set `all_worlds`, and the field `worlds` of #543 is not planned here.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | Only the check of `table::check` in `crates/mu-config/src/layout/table.rs` refuses a layout with no `main`, so the command, the mouse and arrange mode all accept the change once that check goes | a second refusal in `mu-model` or `mu-tui` will still refuse the change | tested | `rg 'MAIN'` finds the one check in `table.rs`. each change of `mu-model/src/layouts.rs` goes through `Layout` and its check. `mu-tui` names `main` only in `view.rs` lines 698 and 795 | none: a fact of the code, which the design holds |
| A2 | The plan is a flat list of numbered lines, so the first `output` of the plan is one clear block, also with nested splits | the first output will depend on the tree | tested | `Layout::steps` in `crates/mu-config/src/layout/mod.rs` keeps the lines in order. the spec client-layout, requirement "A layout is a plan of numbered lines" | none: a fact of the spec |
| A3 | Only `output` blocks stack, so the block in front of the stack of the first output is an output | the pane of the world could be a block that is no output | tested | spec client-layout, requirement "Blocks can share a pane as a stack" | none: a fact of the spec |
| A4 | A layout file with no `main` holds no new field, and each file that a build before the change takes is still good after it | the change will need a migration (rule emdksk4pxe) | tested | the rule `BLOCKS` row of `output` (min 1, max 8) and `table::check` are the only rules. the change removes one condition and adds none. `LayoutFile` gets no field | none: the design states it |
| A5 | An entry of `[world-layouts]` beats the field `layout` whatever the layer, and a key in a device layer beats the same key in `global.toml` | the guide will describe the setup of a second screen wrongly | tested | spec client-layout, requirement "The client draws the layout of the world in focus". spec layout-editing, requirement "The layout here command sets the layout of one world" | none: a fact of the spec |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which output is the pane of a world in a layout with no `main`? | The output on the lowest-numbered line of the plan, or the output in front of its stack. That output stays the pane of the world when it shows no line of that world, or when it shows all worlds | operator | no | yes | yes |
| C2 | How often does the notice of the stream `main` come, and what does it say, in a layout that leaves `main` out? | No change: the same text, one time for each world until a restart, a Reset or 256 newer pairs. The guide shows `quiet` for a second screen | operator | no | yes | yes |
| C3 | Does a change that removes `main` ask for a confirmation? | No. Undo and Esc in arrange mode, and `/place output`, bring it back | operator | no | yes | yes |
| C4 | How does the device layer of a second screen meet a `[world-layouts]` entry of `global.toml`? | Keep the rule that an entry beats the field `layout`. The guide shows `/layout here side` on the second screen for each game or world that has its own entry | operator | no | yes | yes |
| C5 | How does the client core tell a client which pane is the pane of a world? | The snapshot names the block and the pane of the world in focus, or of no world, so the terminal client has no rule of its own | agent | no | no | yes |
| C6 | Does the built-in fallback plan of `mu-model` change? | No. It keeps `output` and `editor below main` | agent | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The change adds no field, no key and no name. It removes one condition of the check of a layout file, so each file that an older build takes is still good (A4) |
| adds | no | The snapshot already carries the layout and the panes, and a new value of it follows that pattern. No dependency and no component |
| hard | no | No stored format changes, so the rule can come back later with a migration of the files that leave out `main`, as any later rule will need |
| visible | yes | A player sees the pane of the alert bar, the scroll keys and the hint move to another output in a layout with no `main` |
| breaks | no | It removes a refusal only. Each layout and each screen with `main` stays the same |

## Walkthrough

1. On the first terminal, the player runs `mu client`. The layout `default` shows, as before.
2. In `clients/layouts/side.toml` the player writes `place = ["output as side", "editor below side"]`, `quiet = ["*"]` and `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`. `mu layout show side` prints the two numbered lines and exits 0.
3. In `clients/devices/side.toml` the player writes `layout = "side"`. On a second terminal, the player runs `mu client --device side`. One pane shows the pages, the channels and the notices, with no `main`.
4. A warning comes. The alert bar shows over the top row of the lines of the pane `side`. PageUp scrolls the pane `side`, and Enter returns it to the bottom.
5. `global.toml` holds `[world-layouts]` with `alpha = "mine"`. When a world of `alpha` has the focus, the second screen draws `mine`. The player runs `/layout here side` there, and the second screen draws `side` for that world from then on.
6. On the first terminal, the player adds `output as notices right of main` and runs `/pane hide main`. The pane of `main` goes, with no confirmation, and the pane `notices` gets the alert bar. `/place output` brings `main` back.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1, A3, C1. `crates/mu-model/src/state/lines.rs` (the pane of `main` of no world that `Panes::new` makes), `crates/mu-model/src/state.rs` (`world` makes the pane of `main` of a new world) | none |
| old-data | A4. `crates/mu-config/src/layout/mod.rs`, `crates/mu-config/src/layout/table.rs` | none |
| evidence | A1 to A5 against the files that they name. C1 to C4 against the answers of the owner in this session | none |
| cells | C1 to C6, the trigger `hard` | none |
| undecided | the walkthrough, steps 4 and 6. the stack case of C1. the hint with no world | none |
| unasked | C5, C6 | none |
| prior-art | the trigger `adds` is no, so no search | none |
| contradiction | C2 against the proposal part "What Changes". C4 against the proposal part "What you notice" | none |

## Objections

None.

## Not yet specified

None.
