---
name: click-world-tab
mode: short
status: adopted
recall: done
---
# Exploration: click-world-tab

## Problem

Question: What does a click of the left button on the world tab row do?

Why: The terminal client captures the mouse, and a click already works on an editor, on a title row and on a pane tab. A player expects the same of a world tab, and there nothing happens (#450).

If nothing is done: A player switches the world only with a key or a command, and a click on a world tab looks broken.

- K1: A later change can add a drag of a world tab (#449), so a press alone must not switch the world.
- K2: An open modal and arrange mode take the mouse first. That does not change.
- K3: The change edits neither `crates/mu-model/src/edge.rs` nor `crates/mu-model/src/state.rs`, because the change `world-id` works on them.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The client model has a command that makes a named world current | The work needs a new command in `edge.rs` | tested | `Command::Focus` in `crates/mu-model/src/edge.rs`, which the entry `world-switch` runs | none: the code holds it |
| A2 | The client gets the release of the left button and each move with the button down | A click has no release to act on | tested | `MOUSE` in `crates/mu-tui/src/screen.rs` turns on the reports, and `release_left` in `crates/mu-tui/src/update.rs` already acts on a click in a title row | none: the code holds it |
| A3 | The columns of a tab follow from the text that the client draws | A click acts on the wrong world | tested | `world_tab_row` in `crates/mu-tui/src/view.rs` draws the row from its first column with no scroll. `tab_cells` in `crates/mu-tui/src/geometry.rs` finds the columns of a pane tab in the same way | none: the code holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | One change for #450 and #646, or two? | Two, and this one goes first | operator | no | yes | yes |
| C2 | Does the press or the release switch the world? | The release, if it is on the tab of the press | agent | no | yes | yes |
| C3 | What does a click beside the tabs do? | Nothing | agent | no | yes | yes |
| C4 | Does a tab show that the mouse is over it? | No | agent | no | yes | yes |
| C5 | Which cells belong to a tab? | Its label, its brackets, its `*` and its counts of sends | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The pressed tab lives in memory from the press to the release |
| adds | no | The change uses the command, the press state and the cell search that the client has |
| hard | no | Two functions of the client decide it, and nothing outside sees it |
| visible | yes | A click that did nothing now switches the world |
| breaks | no | A press in the world tab row did nothing before |

## Walkthrough

- The player starts `mu client`. The first row shows `[alpha/aria] beta/bryn*`.
- The player clicks `beta/bryn`. The row shows `alpha/aria [beta/bryn]`, and the pane shows the lines of `beta/bryn`.
- The player presses the button on `alpha/aria`, moves to `beta/bryn` and releases. Nothing changes.
- The player clicks the empty part of the row. Nothing changes.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1, A2, A3, `crates/mu-tui/src/view.rs` | O1 |
| old-data | Triggers | none |
| evidence | A1 to A3, and the answers of the owner for C1 | none |
| cells | C1 to C5 | none |
| undecided | Walkthrough | none |
| unasked | C2 to C5, against the open points of #450 | none |
| prior-art | No section, because the trigger `adds` is no | none |
| contradiction | C2 against K1 | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | A3 | A tab can move between the press and the release, because a `*` or a count of another tab comes, and then the release is on another world | fixed | C2 compares the world of the press with the world under the release. If they differ, nothing changes | no |

## Not yet specified

None.
