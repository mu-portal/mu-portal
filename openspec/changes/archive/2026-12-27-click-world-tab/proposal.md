# Proposal

## Why

The terminal client captures the mouse, and a click already works on an editor, on the names of a title row and on a pane tab. A click on a world tab does nothing, so a player who uses the mouse still needs a key or a command to switch the world.

Issue #450 tracks this change, in Phase 2. The change closes no other issue.

## What Changes

- A click of the left button on a world tab makes that world the current world, as `world-switch` does with its name.
- The guide of the client says so.

## Choices that the owner notices

- The release of the button switches the world, and not the press. The press and the release must be on the tab of the same world. So a later change can add a drag of a world tab (#449).
- The tab is each cell of its label, its square brackets, its `*` and its counts, such as `(1 waiting)`.
- A click on a space between two tabs, after the last tab, or on `listing worlds`, `no worlds` or `disconnected` does nothing.
- If a tab moves between the press and the release, because a tab before it gets a `*` or a count, the release can be on another world. Then nothing changes.
- A tab does not show that the mouse is over it.
- With a modal open, and in arrange mode, a click on a world tab switches no world, as today.
- No key, default or limit changes, and no setting turns the click off.

Not tested: a click with a real mouse in a real terminal. The tests give the client the reports of the mouse.

## Differences from the convention of the field

A tab of a web browser switches on the press. A world tab switches on the release, as a click on a title row of `mu` does.

## Not in this change

- Links in the lines of a game. Issue #646 holds them, in a change of its own.
- A drag of a world tab, and a choice of the worlds that get a tab. Issue #449 holds both.
- A click with the middle or the right button on a world tab.

## Documentation

The change adds no command, no verb and no concept, and no word of the dictionary. The guide `docs/src/content/docs/guides/client.md` gets the click. The change gets one change note of the kind Added.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-client`: a new requirement for the click on a world tab.

## Impact

`mu-tui` only: the press and the release of the left button, the draw of the world tab row, and the tests. The client model, the API, the configuration and the stored data do not change. No new dependency.
