# Design

## Context

See `proposal.md` for the reason. These facts shape the design:

- `press_left` in `crates/mu-tui/src/update.rs` finds the pane of a press. For the block `tabs` it does nothing. `release_left` then ends a drag of a border, a click on a title row or a selection.
- `Edits` in `crates/mu-tui/src/model/edits.rs` keeps the press until the release: a drag of a border, or the pane of a selection. `forget_press` clears both at the next press.
- `world_tab_row` in `crates/mu-tui/src/view.rs` builds the text of the row as spans, and nothing keeps the columns of a tab. `tab_cells` in `crates/mu-tui/src/geometry.rs` gives the columns of a pane tab, and both the draw and the click use it.
- `Command::Focus` of `mu-model` makes a named world current. The entry `world-switch` runs it.
- Arrange mode and an open modal take each report of the mouse before `press_left` and `release_left`.

## Goals / Non-Goals

**Goals:**

- One function gives the text and the columns of each world tab, so the click and the draw cannot differ.

**Non-Goals:**

- A drag of a tab. The design only keeps it possible.

## Decisions

### D1: The release on the tab of the press is the click

`Edits` gets one more value: the name of the world whose tab took the press. `press_left` sets it for the block `tabs`. Each later press of the left button clears it, also a press that an open modal takes, and so does a screen under the minimum or a load of the journal. A change of the current world does not clear it. `release_left` gets the cell of the release. If the tab under that cell is the tab of the kept world, it runs `Command::Focus` with the name.

The comparison is by the name of the world and not by the cell or by the place in the row. So a tab that moved under the mouse switches no wrong world, and a press and a release on two cells of one tab are still a click.

Alternative: switch at the press. A drag of a tab (#449) would then switch the world at its start.

Alternative: `Drag` with no border, as a title row has. It keeps the cell of the press and gives a click there wherever the release is. A release on another tab would then switch the world, and a tab that moved could give the wrong one.

Alternative: `Command::FocusIndex`. It takes a place as `u8`, and the place can change between the press and the release.

### D2: The world tabs get cells, as the pane tabs have

A new function `world_tab_cells` in `crates/mu-tui/src/geometry.rs` gives each world tab: the name of its world, its spans and its columns in the pane. It holds the code that builds the spans of a tab today. `world_tab_row` puts the same cells in a row with one space between them, and `press_left` and `release_left` look for the cell under the mouse in the first row of the pane. The width of a tab is the sum of the widths of its graphemes from `CellWidth` of ratatui, because the draw places each grapheme with it. The width of the whole text can be another one, for example with a half-width voicing mark.

While the client lists the worlds, or with no world, there is no cell. So no click acts on the words `listing worlds`, `no worlds` and `disconnected`.

### What enforces each rule

The tests of the scenarios enforce both requirements, in `crates/mu-tui/tests/update.rs`. Review alone enforces that the draw and the click use one function.

### Telemetry, seams, diagrams and stored data

The change adds no entry point, no exit point and no seam. It builds no planned part of the architecture and changes no stored data. So it needs no span, no contract test, no diagram and no migration.

## Risks / Trade-offs

- [The change `world-id` works on `mu-model`, and a later change makes a client name a world by its id] → This change edits only `mu-tui`, and it uses the name in one value and one command.
- [The change for the width of an editor works on arrange mode] → Arrange mode takes the mouse before this code, and this change edits none of its files.

## Requirement map

| Requirement | Decision |
|---|---|
| A click on a world tab switches to its world | D1, D2 |
| Any other click in the top row switches no world | D1, D2 |

## Reuse

- The columns of the tabs: `TabCell` and `tab_cells` in `crates/mu-tui/src/geometry.rs`.
- The text of a tab: `tab_spans` in `crates/mu-tui/src/view.rs`, which moves.
- The press until its release: `Edits` in `crates/mu-tui/src/model/edits.rs`.
- The width of a grapheme: `CellWidth` of ratatui, which `crates/mu-tui/src/view.rs` already uses.
- The switch: `Command::Focus` in `crates/mu-model/src/edge.rs`, with no edit of that file.
- The tests: `mouse`, `listed` and `Client` in `crates/mu-tui/tests/update.rs`.

## Invariants

- I1: A click makes a world current only if the press and the release were on the tab of that world. Enforced: `crates/mu-tui/src/update.rs`. Test: `a_release_on_another_tab`.

## Not covered

- A tab that the right edge of the block cuts. Its visible cells work, and the others are not on the screen. The row does not scroll, as today.
- A terminal that draws a character of a label wider or narrower than ratatui places it. The draw of the row has the same limit.
- A click while the journal loads or on a screen under the minimum. The client drops each report of the mouse then, as the spec says, and it forgets a press from before.
- A world that leaves the list between the press and the release. Its tab goes, so the release is not on it.
