# Design

## Context

See proposal.md, Why. Today `on_event` in `crates/mu-model/src/server.rs` calls `Session::mark_unseen` for each event of a world, except an anti-idle input and a line whose streams are all streams of mu. `give_back` in `crates/mu-model/src/texts.rs` marks the world of each returned send. The server records a connect, a disconnect, a login, a message, a custom event and a script error in the stream `main`, so the output `main` shows them. A rule about panes alone does not stop their mark. `explore.md` holds the choices of the requester, C1 to C9.

## Goals / Non-Goals

**Goals:**

- One rule in `mu-model` decides the mark, so each surface gets the same mark.
- The rule reads the same route as the lines of the panes, so a mark never comes for a line that no pane shows.

**Non-Goals:**

- No new field in the protocol or the journal.
- No change to `mark_unseen`, to the clear of the mark at a move of the focus, or to the snapshot.

## Decisions

### D1: The kind and the source of an event decide if it can be news

`on_event` asks `is_news`, a new method of `State` in `crates/mu-model/src/server.rs`. It accepts a line from the game, a prompt from the game with text, a custom event, and an echo event from a script. Each other kind is never news. A list of the kinds that mark is safer than a list of the kinds that do not: a kind that the server adds later starts with no mark, and not with a false one.

Alternative: mark each event that a pane shows. A connect, a login, a message and a script error are in `main`, so they still mark with that rule (explore.md, A2).

### D2: A pane must show the event in a stream that is neither quiet nor a stream of mu

`is_news` removes the quiet streams of the layout of the world and the streams of mu from the streams of the event, and asks `route` for the panes of the rest. If one pane remains, the event is news. For a prompt, a pane of all worlds does not count, because `on_event` puts no prompt into such a pane. The check uses the route of `crates/mu-model/src/state.rs`, so it follows each later rule of where a line goes.

Alternative: a second walk over the outputs of the layout. It copies the rules of `show`, `omit` and the worlds of an output, and can drift from them.

### D3: A disconnect marks when the world was connected before it

`on_event` reads the state of the world before `World::note` takes the event. If that state is `Connected`, the disconnect marks. The drop is news, also when no pane shows its system line, so no pane check applies. A failed attempt to reconnect comes while the state is `Disconnected` or `Reconnecting`, so it gives no mark.

Alternative: a cause in the disconnect event from the server. It needs a change of the protocol, and the requester accepted the mark for a disconnect that the player asked for (explore.md, C6).

### D4: A returned send keeps its mark

`give_back` stays as it is. A returned text waits in the editor of its world, and the player must act on it.

### D5: The terminal client keeps no rule of its own

The terminal client draws `*` from the field `unseen` of the snapshot, as today. The requirement "Keys move the focus" of terminal-client splits into two requirements, because OpenSpec cannot drop the one scenario of a hidden echo from a modified requirement. The text and the other scenarios stay the same.

## Risks / Trade-offs

- [A layout that shows a quiet stream loses the mark for its lines] → The requester chose it (explore.md, C7). The guide of the layouts says so.
- [A disconnect that the player asked for marks] → Accepted (explore.md, C6). The mark goes at the next move of the focus.
- [A new kind of event never marks] → D1 makes this the safe side. A new kind needs its own decision.

## Requirement map

| Requirement | Decision |
|---|---|
| A shown line gives the unseen mark | D1, D2 |
| Other events give no unseen mark | D1 |
| A lost connection gives the unseen mark | D3 |
| A returned send gives the unseen mark | D4 |
| Keys move the focus between worlds | D5 |
| The tab of a world marks unseen news | D1, D5 |

## Reuse

- `is_news` uses `route` of `crates/mu-model/src/state.rs` and `Layout::is_quiet` of `crates/mu-config/src/layout/mod.rs`.
- `is_news` uses `is_game` of `crates/mu-model/src/server.rs`, the check that the prompt path uses already.
- The state check of D3 uses `World::state` of `crates/mu-model/src/state/session.rs`.
- The tests in `crates/mu-model/tests/unseen.rs` (new) use the rig of `crates/mu-model/tests/support/mod.rs`, with the new method `Rig::next_event`.

## Invariants

- I1: A world with the focus never gets the mark. Enforced: `crates/mu-model/src/state/session.rs`. Test: `an_unseen_world` in `crates/mu-model/tests/snapshot.rs`.
- I2: An event that no pane shows in a stream that is not quiet gives no mark, except a lost connection and a returned send. Enforced: `crates/mu-model/src/server.rs`. Test: `a_line_that_no_pane_shows_does_not_mark` and `a_shown_line_of_a_quiet_stream_does_not_mark` in `crates/mu-model/tests/unseen.rs`.
- I3: An echo of a send never marks, whatever the layout and the setting `echo`. Enforced: `crates/mu-model/src/server.rs`. Test: `the_echo_of_a_send_that_a_pane_shows_does_not_mark` in `crates/mu-model/tests/unseen.rs` and `a_hidden_echo_gives_no_mark` in `crates/mu-tui/tests/app.rs`.

## Not covered

- The replay of a journal after a Reset marks a world again for each old event that is news, as a line did before this change. The core cannot tell a replayed event from a new one by the event.
- A change of the layout does not decide the mark again. A world keeps a mark that a line gave under the old layout.
- A disconnect that the player asked for marks, because the event has no cause (explore.md, C6).
