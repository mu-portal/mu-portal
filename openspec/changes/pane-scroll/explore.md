---
name: pane-scroll
mode: short
status: adopted
recall: done
---
# Exploration: pane-scroll

## Problem

Question: How does a reader scroll an output pane that is not the pane of the world, with the wheel and with the keys?

Why: In a layout with `main`, `chat` and `dm`, only the pane of the world scrolls. The older lines of the other panes are on no screen (#829).

If nothing is done: Only the search view shows these lines.

- K1: Each key binding stays configurable through the client layers (bwmw38at5g).
- K2: A wheel step bound to another entry, such as `world-next`, keeps its meaning (#829).
- K3: The wheel in a modal, in arrange mode, on a screen under the minimum and during a load stays as it is.
- K4: "Focus" means only the place where the keys go (decision Command names, rule 3).
- K5: Scroll positions stay in each client and never enter `mu-model` (k8z6psssy9).

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The value of a key binding names an entry and holds no argument | A key could name the block | tested | `openspec/specs/client-config/spec.md`, "A bad binding makes its layer bad" | none: the spec holds it |
| A2 | The title row is a part of its pane | The wheel over a title row finds no pane | tested | `Placed::area` in `crates/mu-config/src/layout/solve.rs`, and the spec client-layout, "The client draws dividers and title rows" | none: the code holds it |
| A3 | Each layout with two panes of outputs shows a title row in each of them | A mark in the title row does not always show | tested | The spec client-layout, "The client draws dividers and title rows" | none: the spec holds it |
| A4 | A scrolled pane always has a scroll bar | A mark in the bar does not always show | tested | The render of `crates/mu-tui/src/pane.rs` drops the anchor when every line fits, and draws the bar in each other case | none: the code holds it |
| A5 | In arrange mode, a wheel step runs only a binding of `[keys.arrange]`, and none is there by default. Under the minimum, it does nothing | K3 names the wrong behavior | tested | `mouse_event` in `crates/mu-tui/src/update.rs`, and the test `the_wheel_does_nothing_in_arrange_mode` | none: the tests hold it |
| A6 | A typed scroll command on the pane of the world has no effect today | The exception of C12 changes a behavior that works | tested | `act` in `crates/mu-tui/src/update.rs`: `submit` runs the command, and then the pane of the world returns to the bottom | none: a test of the change holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which pane do the scroll keys move? | A new entry `scroll-next` gives them to the next output pane, in the order of the screen and then back to the first. PageUp, PageDown, Alt+Home, Alt+End and each typed scroll command follow it. The entries get no argument | operator | no | yes | yes |
| C2 | Which default keys does `scroll-next` get? | Alt+S and `leader s n` | operator | no | yes | yes |
| C3 | What happens when the chosen pane is not on the screen? | The scroll keys move the pane of the world | operator | no | yes | yes |
| C4 | How does the screen show the chosen pane? | The name of its block in front is in reverse in the title row, through the new theme part `title-scroll`. The pane of the world gets no mark | operator | no | yes | yes |
| C5 | Does the wheel stay a keymap entry? | Yes. A step whose entry scrolls acts on the pane under the pointer. Each other entry keeps its meaning. The wheel does not change which pane the keys move | operator | no | yes | yes |
| C6 | Does a sent line return the other scrolled panes to the bottom? | No, only the pane of the world, as before | operator | no | yes | yes |
| C7 | Does a scrolled pane show that newer lines wait below? | Yes, in the last cell of its scroll bar, only after a line came that the pane did not show yet, in each output pane | operator | no | yes | yes |
| C8 | Which sign does the mark use? | `↓`, not the `▼` of the first proposal, because `▼` is the usual end arrow of a scroll bar. Its theme part is `scroll-unseen`, with the colors of `tab-unseen` | agent | no | yes | yes |
| C9 | What does the wheel over a stack scroll? | The block in front, and the tab in front if that block has tabs | operator | no | yes | yes |
| C10 | What does a scroll step over a cell of no output pane do? | It moves the pane of the world, also when `scroll-next` chose another pane | operator | no | yes | yes |
| C11 | To which pane does a title row belong? | To its own pane, so the wheel over it scrolls that pane | operator | no | yes | yes |
| C12 | Does Enter return the pane of the world to the bottom for a typed scroll command? | No. The command alone moves a pane, so it has an effect. Each other Enter returns the pane, as before | agent | no | yes | yes |
| C13 | Does a world switch keep the chosen pane? | Yes, by the id of the block. In a layout without that block, C3 applies until the block is on the screen again | agent | no | yes | yes |
| C14 | What does `scroll-next` do with one output pane? | Nothing, as `editor-next` with one editor | agent | no | yes | yes |
| C15 | Which output do the scroll keys move when another output is in front of `main`? | The output in front. Today, the hidden `main` moves | operator | no | yes | yes |
| C16 | What moves when the output has no line yet? | Nothing, for the wheel and for the scroll keys | operator | no | yes | yes |
| C17 | Which pane has the scroll keys when the screen has no room for the pane of the world? | The first output pane on the screen | operator | no | yes | yes |
| C18 | Does a scroll bar of one row show the mark? | No. The thumb takes its only cell | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | A client layer can hold the name of the new entry and of the two new theme parts |
| adds | yes | The client has no pane that takes the scroll keys apart from the pane of the world |
| hard | no | The step `command-names` shows how a later change renames an entry, and each other choice is code or a default |
| visible | yes | The wheel, a new key and two marks |
| breaks | no | With one output pane, each key and each wheel step acts as before |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The entry `scroll-next` in `[keys]` | A later rename needs a step of `mu migrate`, as `command-names` | Not possible: an entry has one name | A layer can bind several keys to it | Not possible | An older client refuses a layer that names it |
| N2 | The parts `title-scroll` and `scroll-unseen` in `[theme]` | A later rename makes the layer bad until a person or a step corrects it | Not possible: a part has one name | Each layer can set each part, and the fields merge | Not possible | An older client refuses a layer that names it |
| N3 | The id of the block that `scroll-next` chose, in memory only | It follows `/block-rename` in the layout of the current world | It follows the block to its new pane | Not possible: an id is unique in a layout | In a stack, the keys move the block in front | A new block with the same id takes the scroll keys |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | The wheel over one of several panes | borrow | Source of the default mouse bindings of terminal programs | https://raw.githubusercontent.com/weechat/weechat/main/src/gui/curses/gui-curses-key.c https://raw.githubusercontent.com/tmux/tmux/master/key-bindings.c | WeeChat binds the wheel as a key and gives the command the window under the pointer. This is C5. tmux also scrolls the pane under the pointer, but selects it |
| P2 | Keys that scroll a pane while the input stays where it is | borrow | Scroll another pane without moving the input focus | https://raw.githubusercontent.com/emacs-mirror/emacs/master/doc/emacs/windows.texi https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/Config.md | Emacs has `scroll-other-window`, and lazygit has keys that scroll the main view from another panel. In tmux the keys follow the selected pane, but here the editor keeps the focus |
| P3 | A mark for lines that wait below | borrow | Scrolled back indicator for new messages below in a terminal client | https://raw.githubusercontent.com/weechat/weechat/main/doc/en/weechat_user.en.adoc http://gammon.com.au/mushclient/doc/dialog/IDR_MUSHCLTYPE.html https://docs.nebula.gg/docs/cli | WeeChat shows `-MORE(50)-`, and MUSHclient shows `MORE`. Newer clients show `↓` with a text after a new line came. A cell of the scroll bar holds the sign alone |
| P4 | A sent line and a scrolled pane | borrow | Return to the bottom after a sent message | https://docs.polytoken.dev/using-polytoken/navigating-the-conversation/ | A client returns the pane of the conversation. No source returns a side pane |

## Walkthrough

1. The layout has `main`, `chat` and `dm`. The player turns the wheel up over `dm`. The pane `dm` moves back three rows, and `main` and `chat` stay.
2. A page comes. The last cell of the scroll bar of `dm` shows `↓`. The rows of `dm` do not move.
3. The player answers with `page Bob=hi` and Enter. `main` is at the bottom, and `dm` keeps its rows.
4. The player presses Alt+S two times. The title row shows `[dm]` in reverse, and PageDown moves `dm` to its bottom. The `↓` goes.
5. The player presses Alt+S again. The scroll keys move `main`, and no title is in reverse.

```text
[main]                          │[chat]
Aria waves.                     │[Public] Bob: hello
You say, "hi"                   │────────────────────────
                                │[dm]      <- in reverse
                                │Bob pages: are you    ║
                                │there?                █
                                │Bob pages: one more   ↓
```

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A6, N3, and `sync` with `follow_swaps` in `crates/mu-tui/src/model.rs` | O1 |
| old-data | Client layers of today: no name changes, and Alt+S has no default. A layer that binds Alt+S keeps its binding | none |
| evidence | Each operator row against the answer of the operator, who accepted all six recommendations after a check of the conventions | O2 |
| cells | C1 to C18 | none |
| undecided | Each step of the walkthrough, a pane with no rows, and a pane behind the search view | O3 |
| unasked | C12 | O4 |
| prior-art | P1 to P4 and the downloaded sources | none |
| contradiction | C1 with C10: the keys follow the choice, and the wheel over a cell of no output pane does not | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C13 | After `/block-rename`, the stored id names no block, and the keys go back to the pane of the world | fixed | N3: the id follows the rename, as the input focus does in `follow_swaps` | no |
| O2 | C8 | The operator accepted `▼`, and the record says `↓` | fixed | C8 is a row of the agent, and the message to the operator names the change | yes |
| O3 | C1 | A pane with no row for a line can take the scroll keys, and then no key has an effect | refuted | Its title row shows the choice, and the next Alt+S goes on. The design lists the case under Not covered | no |
| O4 | C12 | The issue does not ask for a change of Enter | refuted | C1 says that a typed scroll command follows the choice. With no choice, A6 shows that it has no effect today | yes |

## Not yet specified

None.
