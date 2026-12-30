---
name: spec-followup-scenarios
mode: short
status: adopted
recall: done
---
# Exploration: spec-followup-scenarios

## Problem

Question: Which requirements and scenarios that issue #1130 names do not match the merged code, and what do they have to say?

Why: Follow-up issues added tests and left the spec text as it was. A reader of the specs gets a wrong or a missing answer.

If nothing is done: The next change builds on specs that are not complete.

- K1: No behavior changes. The code decides what is true. (Sean, 2026-12-30)
- K2: Each scenario stands alone, with its values. (Sean, 2026-12-30)
- K3: No spec text changes without a yes of Sean. (Sean, 2026-12-30)

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | An add whose second read fails keeps the files, prints the file and exits with status 1. | The scenario of the add is wrong. | tested | `apply_added` in `crates/mu-server/src/store/worlds.rs`, and `an_add_that_cannot_read_the_directory_again` in `crates/mu-cli/tests/world_edit.rs` | none: the code shows it |
| A2 | OpenSpec refuses a new scenario title inside a modified requirement. | A plain MODIFIED delta is enough. | tested | a trial with openspec in a scratch project on 2026-12-30 | none: engram tbatjgtk2n holds it |
| A3 | The slow connect delays the connect step and no other step. | The CI scenario is wrong. | tested | `crates/mu-server/src/slow_connect.rs` and `connect_step` in `crates/mu-server/src/host.rs` | none: the code shows it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How does the scenario title of entry-view change? | The requirement is removed and added under a new name, as on issue #216. | agent | no | no | no |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | Only spec texts and one test name change |
| adds | no | No dependency and no new pattern |
| hard | no | A later change can edit a spec text again |
| visible | no | mu does the same as before |
| breaks | no | No behavior changes |

## Not yet specified

None.
