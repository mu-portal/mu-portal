---
name: activity-mark
mode: short
status: adopted
recall: done
---
# Exploration: activity-mark

## Problem

Question: Which events of a world that is not the current world give the `*` mark of its tab?

Why: Issue #703. The `*` mark shows for most worlds, but a switch to the tab shows no new line. The player cannot trust the mark, so the player checks each tab by hand.

If nothing is done: The core marks a world for each event except an anti-idle input and a line of a stream of mu. A connect, a login, a message, a script error, an empty prompt, the echo of a send, each failed reconnect attempt and a line that no output shows all set the mark.

- K1: The mark stays per world, not per output. Read positions per output wait for presence (#539).
- K2: The rule lives in `mu-model`, so each surface gets the same mark.
- K3: Tests use made-up worlds and texts, and no real game text or player name.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | Today every listed event kind sets the mark | the bug has another cause, and the fix misses it | tested | `crates/mu-model/tests/unseen.rs` failed for 11 of 14 kinds before the fix: a line that no output shows, a shown quiet stream, an empty prompt, connect, login, custom, message, script error, the echo of a send twice, an echo event | none: a test holds it |
| A2 | The server records connect, disconnect, login, message, custom and script error in the stream `main`, so a rule about outputs alone does not stop their mark | the rule about outputs alone is enough, and the kind check is not needed | tested | `record` in `crates/mu-core/src/session.rs` uses `Streams::main()`, and `Source::of` in `crates/mu-core/src/event.rs` gives each kind its source | none: the code holds it |
| A3 | The world state before a disconnect event tells a lost connection from a failed reconnect attempt | a failed attempt marks, or a lost connection does not | tested | `World::note` in `crates/mu-model/src/state/session.rs` sets `Connected` on a connect event and `Disconnected` on a disconnect event, and the list sets `Reconnecting`. The tests `a_lost_connection_marks` and `a_failed_attempt_to_reconnect_does_not_mark` | none: a test holds it |
| A4 | A disconnect event does not say who asked for it | a disconnect that the player asked for could skip the mark | accepted | `record_once` in `crates/mu-core/src/session.rs` records each disconnect with the origin `system` | none: the operator accepted the limit in C6, and no hard choice depends on it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Does a line of the game mark? | Yes. It marks when an output of the layout of its world shows it in a stream that is neither quiet nor a stream of mu | operator | no | yes | yes |
| C2 | Does a prompt with text mark? | Yes, by the rule of C1, and an output of all worlds does not count, because it shows no prompt. An empty prompt never marks | operator | no | yes | yes |
| C3 | Does a disconnect mark? | Only the disconnect that ends a live connection. A failed reconnect attempt does not mark. No rule about outputs applies | operator | no | yes | yes |
| C4 | Does a returned send mark? | Yes, as today | operator | no | yes | yes |
| C5 | Does a line that a script records for the player mark? | Yes: a custom event, and an echo event with the source `script`, by the rule of C1 | operator | no | yes | yes |
| C6 | Does a disconnect that the player asked for mark? | Yes, the same as a lost connection, because the event does not tell them apart | operator | no | yes | yes |
| C7 | Does a quiet stream stop the mark of a line that an output shows? | Yes. An output must show one of the streams of the line that is not quiet, or the line gives no mark. The Layouts guide and the spec say so | operator | no | yes | yes |
| C8 | Does a line that shows only in an output of all worlds mark? | Yes, as today, until presence (#539) | operator | no | yes | yes |
| C9 | Which events never mark? | A connect, a login, a message, a script error, the echo of a send, an anti-idle input, a typed text and an empty prompt | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The mark is state of the client core only. No file, journal field or key changes |
| adds | no | The change edits one rule in `on_event` of `mu-model` and adds no dependency or pattern |
| hard | no | The rule is client code with no stored data, so a later release can change it |
| visible | yes | The player sees the `*` mark in the top row |
| breaks | yes | Events that marked before stop marking, and a quiet stream that an output shows stops marking |

## Walkthrough

- The player has the worlds `alpha/aria` and `beta/bryn`, with `alpha/aria` as the current world, and the layout `default`.
- `beta/bryn` connects and logs in. The top row shows `[alpha/aria] beta/bryn`, with no `*`.
- The game of `beta/bryn` sends a prompt with no text, then a GMCP-style message. The tab stays `beta/bryn`.
- The game of `beta/bryn` sends a line in `main`. The tab shows `beta/bryn*`. Alt+Right shows the line and clears the mark.
- The player goes back to `alpha/aria`. The connection of `beta/bryn` drops. The tab shows `beta/bryn*`, and the output `main` of `beta/bryn` holds the system line of the disconnect.
- The player makes `beta/bryn` the current world, and then `alpha/aria` again. Each failed reconnect attempt of `beta/bryn` adds a system line, and the tab stays `beta/bryn`.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A player with a layout that shows a quiet stream, such as `chan-*`, loses the mark for those lines | accepted | The operator chose C7 |
| R2 | A world whose connection drops while the player watches another tab gets no other sign than the mark | designed-out | C3 keeps the mark for a lost connection |
| R3 | The server adds a new event kind later, and it never marks | accepted | The rule lists the kinds that mark, so a new kind starts quiet and needs its own decision. The operator accepted the list of C9 |
| R4 | The spec scenarios of an anti-idle line stop holding | tested | An anti-idle input is kind `input` from `system`, which C9 lists. The tests in `crates/mu-tui/tests/app.rs` and `crates/mu-model/tests/pictures.rs` still run |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C1, C3, A3, `World::note`, `route` in `crates/mu-model/src/state.rs` | none |
| old-data | Triggers stores, `reset` in `crates/mu-model/src/state/session.rs` | none |
| evidence | A1 to A4 and the answers of the operator in this session | none |
| cells | C1 to C9, columns hard and notice | none |
| undecided | Walkthrough, R1 to R4, C8 | none |
| unasked | Problem, C5, C8 | none |
| prior-art | Triggers adds | none |
| contradiction | C2 against C8, C3 against C6, C7 against R1 | none |

## Objections

None.

## Not yet specified

None.
