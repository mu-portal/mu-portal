# Proposal

## Why

The `*` mark of a world tab shows for most worlds, but a switch to the tab shows no new line. The core marks a world for almost each event, also for events that the player cannot see or that are no news. So the player cannot trust the mark. #703 tracks this change and closes with it.

## What Changes

- The core gives a world without the focus the unseen mark only for news. News is a line of the game, a prompt with text, a custom event of a script or an echo event of a script, when a pane of the layout of its world shows it in a stream that is neither quiet nor a stream of mu.
- A disconnect that ends a live connection marks. A disconnect of a world that was not connected, such as a failed attempt to reconnect, does not mark.
- A returned send marks its world, as today.
- These events no longer mark: a connect, a login, a message, a script error, an empty prompt, the echo of a send, and a line that no pane shows.
- **BREAKING**: a quiet stream now also stops the mark. An output that shows a quiet stream still shows its lines, but those lines give no mark.
- **BREAKING**: the echo of a send gives no mark, also with `echo = "hide"` and also for a send from another client. Today a hidden echo marks.

What you notice:

- With the layout `default`, the tab of a world gets `*` for a game line in `main`, and not for the connect, the login or the echo of a send.
- A prompt with text marks, and an empty prompt does not.
- When the connection of a world drops, its tab gets `*`. Each failed attempt to reconnect adds a system line, but no `*` after you saw the world.
- A disconnect that you ask for, from the tab of another world, also marks the world. The event does not say who asked for it.
- Even if an output shows it, a line of a channel that your layout keeps quiet gives no `*`.
- A line that shows only in a pane of all worlds still marks its world, as today.

Differs from the convention of the field: a MUD client usually marks a world for each line that the game sends. Here the layout decides: a line that no pane shows, or that shows only in a quiet stream, is no news.

Not tested: no case needs a live game.

Not in this change:

- A mark for each pane, or read positions. Presence (#539) holds them.
- A cause in the disconnect event, so that a disconnect that the player asked for gives no mark.
- A mark for a message (such as GMCP) or a script error.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-model`: a new requirement says which events give the unseen mark of a world.
- `terminal-client`: the requirement "Keys move the focus" points to that rule, and the scenario of a hidden echo now gives no mark.

## Impact

- `crates/mu-model`: the rule of the mark in `on_event` of `src/server.rs`, and the tests in `tests/unseen.rs`.
- `crates/mu-tui`: the test of a hidden echo in `tests/app.rs`.
- The guides of the client and of the layouts, which say what gives the mark and what a quiet stream does.
- No change to the server, the protocol or stored data. No new dependency.
