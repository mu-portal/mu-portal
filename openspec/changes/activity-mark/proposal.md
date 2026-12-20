# Proposal

## Why

The `*` mark of a world tab shows for most worlds, but a switch to the tab shows no new line. The core marks a world for almost each event, also for events that the player cannot see or that are no news. So the player cannot trust the mark. #703 tracks this change and closes with it.

## What Changes

- The core gives a world that is not the current world the unseen mark only for news. News is a line of the game, a prompt with visible text, a custom event of a script or an echo event of a script. To be news, it must show in an output of the layout of its world, in a stream that is neither quiet nor a stream of mu. An output that omits one of the streams of the line does not show it.
- A disconnect that ends a live connection marks. A disconnect of a world that was not connected, such as a failed attempt to reconnect, does not mark.
- A returned send marks its world, as today.
- These events no longer mark: a connect, a login, a message, a script error, a prompt with no visible text, the echo of a send, a send of a script, and a line that no output shows.
- The requirement "Keys change the current world" of terminal-client splits in two. The keys move to the new requirement "Alt and an arrow change the current world" with the same text and scenarios. The mark of a tab moves to the new requirement "The tab of a world marks unseen news", which points to the rule of the core.
- **BREAKING**: a quiet stream now also stops the mark. An output that shows a quiet stream still shows its lines, but those lines give no mark.
- **BREAKING**: the echo of a send gives no mark, also with `echo = "hide"` and also for a send from another client. Today a hidden echo marks.

What you notice:

- With the layout `default`, the tab of a world gets `*` for a game line in `main`, and not for the connect, the login or the echo of a send.
- A prompt with text marks. An empty prompt, or one of only color codes or spaces, does not.
- When the connection of a world drops, its tab gets `*`. Each failed attempt to reconnect adds a system line, but no `*` after you saw the world.
- A disconnect that you ask for, while another world is the current world, also marks the world. The event does not say who asked for it.
- Even if an output shows it, a line of a channel that your layout keeps quiet gives no `*`.
- A line that shows only in an output of a set of worlds still marks its world, as today.

Differs from the convention of the field: a MUD client usually marks a world for each line that the game sends. Here the layout decides: a line that no output shows, or that shows only in a quiet stream, is no news.

Not tested: no case needs a live game.

No new term: the change adds no command, key, noun or verb. The glossary, the command reference and the decision page Command names stay as they are.

Not in this change:

- A mark for each output, or read positions. Presence (#539) holds them.
- A cause in the disconnect event, so that a disconnect that the player asked for gives no mark.
- A mark for a message (such as GMCP) or a script error.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-model`: new requirements say which events give the unseen mark of a world.
- `terminal-client`: the requirement "Keys change the current world" splits into the keys and the mark of a tab, and the scenario of a hidden echo now gives no mark.

## Impact

- `crates/mu-model`: the rule of the mark in `on_event` of `src/server.rs`, and the tests in `tests/unseen.rs`.
- `crates/mu-tui`: the test of a hidden echo in `tests/app.rs`.
- The guides of the client and of the layouts, which say what gives the mark and what a quiet stream does.
- The planned change output-worlds modifies "Keys change the current world" too. The change that archives second moves its delta to the new requirements.
- No change to the server, the protocol or stored data. No new dependency.
