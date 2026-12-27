---
name: tab-step-after-first-list
mode: short
status: adopted
recall: done
---
# Exploration: tab-step-after-first-list

## Problem

Question: When may a tab command run, if the current world of the core changed after the client drew its screen?

Why: A player types `/tab-next` before the first list of the worlds arrives. The list then makes a world current, and the Enter does nothing and says nothing (#749). The test `a_reply_goes_to_the_world_of_the_tab` failed two times on Linux for this reason.

If nothing is done: The client sometimes loses an Enter, and the test keeps failing at random.

- K1: A command never acts on a tab that the client did not show in front.
- K2: The tests hold no sleep and no wall-clock wait.
- K3: The change merges before #905, which works on the same crate.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The refusal comes from the compared worlds, and the terminal passes the Enter on | The fix is in the wrong place | tested | The test `the_first_list_between_a_command_and_its_enter` in `crates/mu-tui/tests/update.rs` forces the order of events. It leaves the same editor row and the same tabs as the two failures of the CI, and it passes with the trial fix | none: the design holds it |
| A2 | A tab id names one tab of one pane, also over two worlds | A command acts on a tab that the client did not show | tested | `Tabs` in `crates/mu-model/src/state/tabs.rs` gives each id from one counter, and `key_of` in `crates/mu-model/src/key.rs` gives a pane of one world another key for each world | none: the design holds it |
| A3 | A reply goes to the world of the tab, and not to the current world, in a pane of several worlds | A reply can go to a wrong world after the change of the current world | tested | `reply_check` in `crates/mu-model/src/tab_commands.rs` takes the world of the tab first. A tab with no world is in a pane of one world, and A2 refuses it there | none: the code holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What must be the same for a tab command to run? | The layout on the screen and the shown tab in front. The current world can be another one | operator | no | yes | yes |
| C2 | Which commands does it cover? | `tab-next`, a click on a tab and `tab-send` | operator | no | yes | yes |
| C3 | What about `pane-next`, which has the same silent refusal? | A follow-up issue | operator | no | yes | yes |
| C4 | What happens in a pane that has no tab, if the current world changed? | The command does what it does today in a pane with no tab: no tab changes, and no page goes out | agent | no | no | no |
| C5 | Which change comes first, this one or #905? | This one. #749 blocks #905 | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The compared values live in memory only, and no file or message gets a new field |
| adds | no | The check uses the tab ids that `Seen` holds already |
| hard | no | One function decides it, and a later change can narrow it again |
| visible | yes | A command that was lost now runs |
| breaks | no | A command that ran before still runs |

## Walkthrough

- The owner starts `mu client` with a pane `pages` that has `worlds = ["*"]` and `group = "player"`. The row shows `[pages] | [all] bryn:Bob`, and no world is current yet.
- The owner types `/tab-next`. The list of the worlds arrives, and the core makes `alpha/aria` current.
- The owner presses Enter. The row shows `[pages] | all [bryn:Bob]`, and the editor is empty.
- The owner types `/tab-send hi`. The line goes to `beta/bryn`, the world of the tab.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1, A2, A3, `crates/mu-model/src/tab_commands.rs` | O1 |
| old-data | Triggers, `crates/mu-model/src/edge.rs` | none |
| evidence | A1 to A3, and the messages of the owner for C1, C2, C3 and C5 | none |
| cells | C1 to C5 | none |
| undecided | Walkthrough, C4 | none |
| unasked | C2, C3 | none |
| prior-art | No section, because the trigger `adds` is no | none |
| contradiction | C1 against C4, K1 against C1 | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C1 | A pane with no tab has no id to compare, so a command could act on a pane of another world | refuted | If only one of the two panes has a tab, the comparison finds a difference and refuses. If neither has one, no tab exists to act on. `has_its_tabs` in `crates/mu-model/src/tab_commands.rs` compares both cases | no |

## Not yet specified

None.
