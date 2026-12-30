# Design

## Context

See `proposal.md` for the reason. The code that the spec deltas describe is merged. The owner read each new text on 2026-12-30 and agreed to it.

One scenario has no test that decides all of its THEN lines. "A choice before the warning shows" has a test that stops at the second save and does not look at the second warning.

## Goals / Non-Goals

**Goals:**

- Each requirement of the deltas matches the merged code.
- A test decides each scenario of the deltas.

**Non-Goals:**

- A change to the code of `mu`. If a test fails, the work stops, and the owner decides whether the spec or the code is wrong.

## Decisions

### D1: The spec follows the merged code

Each text states what the code does today. The layout warning keeps its one text, although an issue proposes a shorter one for a choice that waits. The alternative is to change the code in the same change. That hides a change of behavior behind a change of text.

### D2: A scenario title changes with a new requirement name

OpenSpec refuses a delta that drops a scenario, and a new title counts as a drop. So the delta removes the requirement "The editing keys follow readline" and adds it under the name "The keys that delete and undo follow readline". The alternative is to edit the main spec by hand at the archive, which no review reads.

### D3: One test gets the second warning

The test `a_choice_that_waits_at_the_warning_asks_again` in `crates/mu-model/tests/layout_writes.rs` gets a refusal of the second save and a check of the second warning. A test of the built binary cannot hold the answer of the server back, so it cannot put the choice before the warning.

### D4: What enforces the rules, and the telemetry

Tests enforce each requirement, and `tasks.md` names them. The change adds no entry point, no exit point and no seam, so it adds no span and no metric. No format of stored data changes, so there is no migration.

## Risks / Trade-offs

- [Another change edits the same requirement before the archive] → A merge of the newest `main` and a comparison with the main spec show it. Task 2.1 does both.

## Requirement map

| Requirement | Decision |
|---|---|
| A resize keeps the top line | D1 |
| Only a safe URL is a link | D1 |
| The same save again replaces the layout | D1, D3 |
| The keys that delete and undo follow readline | D1, D2 |

## Reuse

- The second warning follows the helpers `conflict` and `warnings` in `crates/mu-model/tests/layout_writes.rs`.
- The new name of the test of Ctrl+R stays in `crates/mu-tui/tests/editor.rs`.

## Invariants

None.

## Not covered

- The warning says `Do the same again to replace it` also when a choice waited behind the save, so the same change once more gives the warning again. A new text is a change of behavior.
- The text of the spec `client-overlay` about the key that opens the history search. Another planned change edits that file.
