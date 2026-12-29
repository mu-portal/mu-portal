---
name: pane-tab-step
mode: short
status: adopted
recall: done
---
# Exploration: pane-tab-step

## Problem

Question: How does a player step the pane tabs of each pane of a layout with one key, forward and back?

Why: The owner plays with a layout that has a `chat` pane and a `dm` pane, in Rex on macOS. `pane-tab-next` steps only the first pane with a group, and no entry steps back (#980).

If nothing is done: A click is the only way to the tabs of the second pane.

- K1: The record of the change `key-arguments` (`openspec/changes/archive/2026-12-29-key-arguments/explore.md`) holds the facts and the decisions of the four key changes. Its rows C3, C4 and C6 decide the name `pane-tab-prev`, the pane of a step with no name, and the default keys. This record does not decide them again.
- K2: The terminal client and the later Mac app use one interface of the client model (engram k8z6psssy9). A new field of it is a change for both.
- K3: The quit code, the editor state, the other default keys (#979), the key hints (#987) and an editor bound to a pane (#981) stay as they are.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The core does not know which pane has the scroll keys, and it needs that for a step with no name | The interface needs no new field | tested | `scroll_block` is a field of the terminal client (`crates/mu-tui/src/model.rs:122`). A typed `/pane-tab-next` is read by `State::send` in the core with only the value `Seen` (`crates/mu-model/src/commands.rs`), and `Seen` holds no such pane (`crates/mu-model/src/edge.rs:445`) | none: the code holds it |
| A2 | The pane that has the scroll keys by default is the pane of the world, which has no group in the layout of the owner. So a step with no name goes to the first pane with tabs until `scroll-next` runs | Alt+period does nothing before Alt+S | tested | `default_place` in `crates/mu-tui/src/geometry.rs`, and C4 of the record of K1 for a pane with no tabs | none: the code holds it |
| A3 | `alt+n` and `alt+p` reach the client in Rex, and no default binds them | A player needs other keys for a second pane | tested | F27 of the record of K1 names both keys. `crates/mu-config/src/default-keys.toml` binds neither. The editor widget reads them as a move by a paragraph (F10 of that record) | none: the record of K1 holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What does a step do for a named pane whose block is not in front, is not on the screen, or has no tabs? | It changes nothing and shows a warning | operator | no | yes | yes |
| C2 | How does a second pane, such as `dm`, get a single key? | The player binds `alt+n` to `pane-tab-next dm` and `alt+p` to `pane-tab-prev dm` in a layer. The guide shows this example. No default key names a pane or a place of a pane | operator | no | yes | yes |
| C3 | Which pane does a typed step with no name take? | The same pane as a key: the pane that has the scroll keys, if it has tabs, else the first pane with tabs. The client gives the block in front of the pane of the scroll keys to the core with each command | agent | no | yes | yes |
| C4 | Where does a step back from the tab `all` go? | To the last tab, as the step forward goes from the last tab to `all` | agent | no | yes | yes |
| C5 | Does a step change which pane has the scroll keys? | No | agent | no | yes | yes |
| C6 | Which values does the completion of the pane name offer? | Each block of the layout, the values of the kind `ArgKind::Block` of today | agent | no | yes | yes |
| C7 | What does the list of commands do with the two entries? | It opens the argument step, as for each entry that takes an argument. Enter on an empty field runs the entry with no name | agent | no | yes | yes |
| C8 | What does a step do for a named pane that the layout holds, but for which the screen has no room? | It steps the tab, with no warning. The core does not know the size of the screen, and the step of today has the same limit | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | A client layer stores the name of a pane as the argument of a binding |
| adds | no | The entry, the argument and the value that a client gives with a command exist as patterns in `crates/mu-model` |
| hard | no | The name `pane-tab-prev` and the form of the argument are decided in the record of K1. Each choice here changes no stored data |
| visible | yes | The owner presses the keys each day |
| breaks | no | No entry, key or value goes away. `pane-tab-next` with no name takes another pane than today only after `scroll-next`, which C4 of the record of K1 decides |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The name of a pane as the argument of a binding, such as `pane-tab-next dm` | `block-rename` changes the layout and no layer. The key then shows the warning of C1, which names the missing pane | The binding is in a layer and not in a layout, so it works in each layout with a pane of that name | A copied layout keeps the names of its panes, so the binding works there | not supported: two panes do not merge | A pane that is made again with the same name works with the binding |

## Walkthrough

1. The owner starts the client in Rex with a layout of the panes `main`, `chat` and `dm`. Both `chat` and `dm` have a group.
2. The owner presses Alt+period. `[chat] | [all] chan-public chan-mage` becomes `[chat] | all [chan-public] chan-mage`.
3. The owner presses Alt+comma two times. The tab `all` is in front, then the last tab `chan-mage`.
4. The owner writes `"alt+n" = "pane-tab-next dm"` and `"alt+p" = "pane-tab-prev dm"` into `[keys]` of a layer. Alt+N and Alt+P then step the tabs of `dm`, and `chat` does not change.
5. The owner presses Alt+S two times. `dm` has the scroll keys, and Alt+period steps the tabs of `dm`.
6. The owner switches to a world whose layout has no `dm`, and presses Alt+N. The alert bar shows `no block on the screen is named dm, so /pane-tab-next changed nothing`.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A3, N1, `crates/mu-model/src/tab_commands.rs`, `crates/mu-tui/src/geometry.rs` | none |
| old-data | The layers of today: `pane-tab-next` with no argument stays a good value. `KEY_ARGUMENT_VALUES` still writes it | none |
| evidence | A1 to A3 against the files. C1 and C2 against the two answers of the owner in this conversation | none |
| cells | The cells `hard` and `notice` of C1 to C8. No choice changes stored data | none |
| undecided | The six steps of the walkthrough and N1 | none |
| unasked | C1 to C8 against #980. The completion and the list of commands follow from the argument | none |
| prior-art | No new search. P1 to P3 of the record of K1 hold the sources | none |
| contradiction | C2 and C3 against C4 and C6 of the record of K1, and K3 | none |

## Objections

None.

## Not yet specified

None.
