---
name: quit-confirm
mode: short
status: adopted
recall: done
---
# Exploration: quit-confirm

## Problem

Question: How does a person leave the terminal client on purpose with little effort, while a slip or a held key does not end it?

Why: Two presses of Ctrl+C or Ctrl+D in 2 seconds end the client. The owner left the client by accident on 2026-12-28.

If nothing is done: A held Ctrl+D ends the client, and the lines that wait for the server are lost.

- K1: Each key binding stays configurable through the client layers, and `crates/mu-config/src/default-keys.toml` is the one source of the default keys (engram bwmw38at5g).
- K2: A modal is drawn over the layout, one at a time, it takes the input, and Esc closes it (engram k7nktc8y4y).
- K3: Under 40 columns or 8 rows, the client draws one row and no box (engram nhwq18mq6e).

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A repeat of a held key counts as a second press today | A held key is no cause of the fault | tested | `crates/mu-tui/src/screen.rs:154` asks only for `DISAMBIGUATE_ESCAPE_CODES`, and `on_key` in `crates/mu-tui/src/update.rs` drops only a release | none: the code holds it |
| A2 | The text of an editor survives a quit, if the draft file works | The box must warn of each text in an editor | tested | `save_last` in `crates/mu-tui/src/run.rs` saves each draft and waits for the end of the saves, for at most 2 seconds | none: the spec `editor-drafts` holds it |
| A3 | Space types text in the other modals | Space can be a key of the modal context | tested | `dispatch_key` in `crates/mu-tui/src/update.rs` gives a printable character to the filter of the open modal | none: the spec `client-overlay` holds it |
| A4 | A client layer that exists today stays good with one more table of keys | The change needs a step of `mu migrate` | tested | `context_of_table` in `crates/mu-config/src/layer.rs` refuses each unknown table, so no good layer holds `[keys.confirm]` today | none: the code holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What does a key of `client-quit` do? | It opens a confirm box. It does not end the client, and a second press does not either | operator | no | yes | yes |
| C2 | Which keys act in the box? | Only Esc, which cancels, and Enter or Space, which confirm. Each other key does nothing, also one of the three with a modifier | operator | no | yes | yes |
| C3 | What does the box warn of? | Only what the quit loses: the lines that are not sent yet, and the drafts that are not saved | operator | no | yes | yes |
| C4 | Do `/client-quit` and the list of commands ask? | They end the client at once. If the quit loses something, they open the box | operator | no | yes | yes |
| C5 | Is there a setting for the two presses of today? | No | operator | no | yes | yes |
| C6 | Where do the keys of the box come from? | From a new table `[keys.confirm]`, with the entries `modal-run` and `modal-close` | agent | yes | yes | yes |
| C7 | What happens if the layers leave no key to confirm or no key to cancel? | The client refuses the bindings of the table, uses its default keys and warns, as arrange mode does | agent | no | yes | yes |
| C8 | What happens to a modal that is open? | It closes when the box opens, and it does not come back | agent | no | yes | yes |
| C9 | What do a resize and the start or the end of a catch-up do to the box? | Nothing. The question stays until the user answers it | agent | no | yes | yes |
| C10 | What shows on a screen that is too small, and during a catch-up? | The question as one line, with the same keys | agent | no | yes | yes |
| C11 | Does the mouse act in the box? | No, and a wheel step in `[keys.confirm]` makes its layer bad | agent | no | yes | yes |
| C12 | Does the question of a row in the draft list change? | No. It asks in a row and is no box | agent | no | no | no |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | A client layer can hold the new table `[keys.confirm]` |
| adds | no | Three modals or modes have a key context of their own already, and the box follows them |
| hard | yes | People write the name of the table into their files |
| visible | yes | The owner sees the box at each quit |
| breaks | yes | A second press of the key does not end the client any more |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The table `[keys.confirm]` in a client layer | The key context is fixed in the code, so a rename needs a step of `mu migrate` | The layer moves as a file, and the table goes with it | A copy of a layer holds the same bindings | The layers merge key by key, as the other tables do | A layer with no such table gives the default keys |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C6 | A table of its own, `[keys.confirm]`. Each key stays configurable, and no other modal changes. The reply of the server gets one more list | none | `crates/mu-config/src/layer.rs` |
| C6 | The table `[keys.modal]`, with Space as a fixed key of the box. It breaks K1, because nobody can change Space | none | `crates/mu-tui/src/update.rs` |
| C6 | The table `[keys.modal]`, with Space bound to `modal-run`. A filter then takes no space, as A3 says | A3 | `crates/mu-tui/src/update.rs` |

## Walkthrough

The user types a text and presses Ctrl+D by accident. The help was open and closes. The box shows:

```text
╭ leave the client? ───────────────╮
│ 2 lines not sent yet are dropped │
│ enter or space leaves, esc stays │
╰──────────────────────────────────╯
```

The user holds Ctrl+D, and nothing happens. The user presses Esc, the box closes, and the editor holds its text. Later the user presses Ctrl+C and Enter, and the client ends.

On a screen of 30 columns, the first row shows `2 unsent; leave? enter yes, esc no`, cut at the right edge.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | After a slip on Ctrl+D, a person who types on without a look loses the letters, and the first space ends the client | accepted | The owner chose the keys of the box on 2026-12-30, after a message that named the same risk for Enter. The plan names the risk for Space too. The drafts survive the quit, as A2 says |
| R2 | A person who knows the two presses presses Ctrl+C two times and stays in the client | designed-out | The box names its keys |
| R3 | An Enter for the box goes to the editor and sends its text, because the box closed on its own | designed-out | C9: only an answer closes the box |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A4, the three options, the table of stored names | O1 |
| old-data | A4 and `crates/mu-server/src/migrate/command_names.rs` | none |
| evidence | C1 to C5 against the messages of the owner on 2026-12-30, A1 to A4 against the files | none |
| cells | C7 to C12 | none |
| undecided | The walkthrough, `sync` and `end_load` in `crates/mu-tui/src/model.rs` | none |
| unasked | C6 and C7 | none |
| prior-art | No search ran, because the trigger `adds` is no | none |
| contradiction | C2 against C9 and K2 | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C2 | `Keymap::get` gives a modified key the entry of the plain key, so Ctrl+Enter confirms | fixed | C2 now means the exact keys, as the completion menu reads them with `get_exact` in `crates/mu-tui/src/keymap.rs` | yes |

## Not yet specified

None.
