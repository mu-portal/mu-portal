# Design

## Context

See `proposal.md` for the reason. The code that the spec deltas describe is merged. The owner read each new text on 2026-12-30 and agreed to it.

Three scenarios have no test that decides all of their THEN lines. The tests of "A choice in between" and "A choice before the warning shows" stop at the second save and do not look at the second warning. The test of "A resize that shows the newest line" does not look at the rows right after the resize. "A save before the warning shows" and the two scenarios of Ctrl+U with a selection have no test.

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

### D3: The layout tests are tests of the client model

`crates/mu-model/tests/layout_writes.rs` gets a refusal of the second save and a check of the second warning in `a_choice_that_waits_at_the_warning_asks_again` and `a_choice_in_between_asks_again`. It gets the new test `a_save_that_waits_at_the_warning_does_not_count`. These tests set the order of the commands and the answers of the server exactly. A test of the built binary can hold an answer back with a relay, but it adds only the file of the layout, and the server alone decides that file: a save that names no version never writes over a layout, as `a_layout_that_changed_after_the_warning_stays` in `crates/mu-cli/tests/client.rs` shows.

### D4: What enforces the rules, and the telemetry

Tests enforce each requirement, and `tasks.md` names them. The change adds no entry point, no exit point and no seam, so it adds no span and no metric. No format of stored data changes, so there is no migration.

## Risks / Trade-offs

- [Another change edits the same requirement before the archive] → A merge of the newest `main` and a comparison with the main spec show it. Task 2.1 does both.

## Requirement map

| Requirement | Decision |
|---|---|
| A resize keeps the top line | D1 |
| A time divider scrolls as a row and counts as no line | D1 |
| Only a safe URL is a link | D1 |
| The same save again replaces the layout | D1, D3 |
| Before the warning, a choice counts and a save does not | D1, D3 |
| The keys that delete and undo follow readline | D1, D2 |

## Reuse

- The second warning and the new test follow the helpers `conflict` and `warnings` in `crates/mu-model/tests/layout_writes.rs`.
- The new name of the test of Ctrl+R stays in `crates/mu-tui/tests/editor.rs`.

## Invariants

None.

## Not covered

- The warning says `Do the same again to replace it` also when a choice waited behind the save, so the same change once more gives the warning again. A new text is a change of behavior.
- Ctrl+U with a selection and the cursor at the start of a line does nothing. The code looks wrong there, and issue #1139 holds the fix.
- The command `layout-next` makes its choice when the names of the layouts come. If the warning and the repeated save both come before them, that choice does not count yet.
- The text of the spec `client-overlay` about the key that opens the history search. Another planned change edits that file.
