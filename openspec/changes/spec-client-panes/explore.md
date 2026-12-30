---
name: spec-client-panes
mode: short
status: adopted
recall: done
---
# Exploration: spec-client-panes

## Problem

Question: Which requirements and scenarios of the specs that issue #1129 names do not match the merged code, and what do they have to say?

Why: Four follow-up issues changed code and left the spec text as it was. A reader of the specs gets a wrong answer.

If nothing is done: The next change builds on requirements that are not true.

- K1: No behavior changes. The code decides what is true. (Sean, 2026-12-30)
- K2: Each scenario stands alone, with its values. (Sean, 2026-12-30)
- K3: No spec text changes without a yes of Sean. (Sean, 2026-12-30)
- K4: The change does not touch the specs terminal-client, client-commands, client-layout, client-overlay and client-notices. (Sean, 2026-12-30)
- K5: The time of a notice and the hung stream of #535 and #366 are not in this change. (Sean, 2026-12-30)

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The warning for a taken layout name has one text, also when a choice of a layout waits behind the save. | The draft text of #647 is true and goes into the change. | tested | `on_save_refused` in `crates/mu-model/src/server.rs`, `await_confirmation` in `crates/mu-model/src/state/layout_writes.rs`, and the test `a_choice_that_waits_at_the_warning_asks_again` | none: the code shows it |
| A2 | A time divider at the top stays the top row after a resize. | The requirement about a resize needs no exception. | tested | the test `a_resize_with_a_time_divider_at_the_top` in `crates/mu-tui/tests/pane.rs` | none: the code shows it |
| A3 | Ctrl+R opens the history search and brings back no undone edit. | The new scenario title is wrong. | tested | the test `ctrl_r_brings_back_no_undone_edit` in `crates/mu-tui/tests/editor.rs` | none: the code shows it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What happens to the warning text that #647 proposes? | It stays out, because the code does not show it. The spec states what the code does. | agent | no | no | no |
| C2 | What happens to the text of #472 in the spec client-overlay? | It stays out, and #472 stays open for it. | agent | no | no | no |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | Only spec texts change |
| adds | no | The change adds no dependency, component or pattern |
| hard | no | A later change can edit a spec text again |
| visible | no | mu does the same as before |
| breaks | no | No behavior changes |

## Not yet specified

None.
