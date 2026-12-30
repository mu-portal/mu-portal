---
name: change-spec-rename-bindings
mode: short
status: adopted
recall: done
---
# Exploration: change-spec-rename-bindings

## Problem

Question: which words of the spec `world-rename` must change, so that the spec says what a rename does to the key bindings of a client layer?

Why: since pull request #1102, a rename of a world also writes the new name into the key bindings that name the world. The spec still says that each other line of a client layer file stays.

If nothing is done: the spec refuses what `mu` does, and a later change can remove the behavior because the spec does not ask for it.

- K1: the change alters no behavior of `mu`.
- K2: the change touches only the requirement about the client layer files of the spec `world-rename`, because another change edits the same file near the requirement about the undo.
- K3: each scenario stands alone, and the spec text names no GitHub issue.
- K4: the description of a requirement in a main spec has at most 500 characters, because `openspec validate --specs --strict` refuses a longer one.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | a rename writes the new name only into the bindings of `world-switch`, `world-connect`, `world-disconnect` and `players-refresh` | the requirement names the wrong entries | tested | `WORLD_ENTRIES` in crates/mu-config/src/entries.rs, and the test the_world_entries_are_the_ones_that_take_a_world in crates/mu-tui/tests/keymap.rs | none: no choice is hard to undo |
| A2 | a binding of another entry stays, also if its text holds the old name | the requirement is wrong for `output-set` | tested | the test a_binding_that_does_not_name_the_world_is_not_changed in crates/mu-server/tests/store.rs | none: no choice is hard to undo |
| A3 | the rename changes the bindings in each client layer file | the requirement is too wide | tested | the test the_bindings_and_the_entry_of_a_layer_get_the_new_name in crates/mu-cli/tests/world_rename.rs changes the global layer and a device layer | none: no choice is hard to undo |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | does the code or the spec change? | only the spec, and a small test where a scenario has none | operator | no | no | yes |
| C2 | what does the spec say about `output-set`? | its bindings keep the old name, and the requirement says so | operator | no | no | yes |
| C3 | does one requirement hold the layout entries and the bindings? | no. The requirement of the layout entries gets an exception for the bindings, and a new requirement holds the rule for the bindings, because one text passes the limit of K4 | agent | no | no | no |
| C4 | who approves the spec text? | the operator, row by row, before any other artifact is final | operator | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | the change alters a spec text, and `mu` stores nothing new |
| adds | no | no dependency, no component and no new pattern |
| hard | no | a revert of the spec text restores the old state |
| visible | no | `mu` does the same before and after the change |
| breaks | no | no behavior and no scenario goes away |

## Not yet specified

None.
