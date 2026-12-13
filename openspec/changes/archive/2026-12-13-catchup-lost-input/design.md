# Design

## Context

`CatchUp` in `crates/mu-tui/src/catch_up.rs` holds the state of a load. `on_catch_up_key` and `on_paste` in `crates/mu-tui/src/update.rs` drop input while it is set. `end_catch_up` says which edit the Reset ended.

## Goals / Non-Goals

**Goals:** no part of a cut line reaches a world without a second send.

**Non-Goals:** keeping or replaying dropped input.

## Decisions

### D1: The catch-up remembers that it dropped text
A flag in `CatchUp`, beside `ended`. A second Reset copies it, as it copies `ended`. The key path sets it for a key that `printable` accepts and that the keymap does not run or take as a step. Alternative: count every dropped key. Rejected, because Ctrl+C or a wheel step would hold the next send for no lost text.

### D2: The warning comes at the live point
`end_catch_up` writes it after the notice of an ended edit, so it takes the alert slot.

### D3: The model holds the next send of the editor that lost text
It keeps the key of that editor, because each world has its own. A hold for the whole client would be spent by a send in another world. `submit` reads it after the command parse and after the choice of the world, so a command or a send with no world leaves it. Alternative: hold only if the editor changed after the load. Rejected, because a text from before the load can also miss its end.

## Risks / Trade-offs

- [A user drops one key and then sends much later] → one extra Enter, with a warning that says why.

## Requirement map

| Requirement | Decision |
|---|---|
| A notice says that a catch-up dropped text | D1, D2 |
| The first send after dropped text is held | D3 |
| The client reads its input during a catch-up | D1 |
| Only quit acts during a catch-up | D1 |

## Reuse

- The dropped flag follows the field `ended` of `crates/mu-tui/src/catch_up.rs`.
- The warning uses the notice and hint paths of `crates/mu-tui/src/model.rs`.

## Invariants

- I1: The first send of the editor in focus after a catch-up that dropped text reaches no world. Enforced: `crates/mu-tui/src/update.rs`. Test: `crates/mu-tui/tests/update.rs` `the_first_send_after_dropped_text_is_held`.

## Not covered

- Input that the terminal drops or cuts before the client reads it: the client cannot see it.
- Text that a screen under the minimum drops with no load: the screen says so itself.
- The dropped part may be in the history of nothing: the client keeps no copy.
- A dropped Enter or editing key, such as Backspace: it loses no typed text, and the editor shows what it holds.
- Lines that wait in the input buffer behind the first Enter: a second Enter there sends before the user reads the warning. The owner chose that the second Enter sends.
- A key that ends a waiting key sequence: it types nothing with no load either.
- A command that the cut leaves, such as a line that now starts with `/`: it is no send to a world.
