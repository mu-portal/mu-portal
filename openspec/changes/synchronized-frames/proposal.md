# Proposal

## Why

The GitHub issue #495 tracks this change, and the change closes it. When new output scrolls a pane, the cursor shows at many places on the screen before it comes back to the editor. A terminal that animates the cursor makes this very visible.

The cause is confirmed on the built binary in a pseudo-terminal. In a frame that scrolls the pane, the client writes cursor moves to each changed row while the cursor stays visible. Then it shows the cursor, flushes, and moves the cursor to the editor in a second flush. Nothing tells the terminal that these writes are one frame, so it can paint any state between them.

## What Changes

- The client begins each frame with ESC `[?2026h` and ends it with ESC `[?2026l` (synchronized output, DEC private mode 2026). The end comes after the last move of the cursor in the frame.
- The exit of the client, and the panic hook, turn off mode 2026 before they turn off the other modes.

## Not in this change

- No probe of mode 2026. A terminal that does not know the mode ignores it, so the client sends it to each terminal.
- No other change to the cursor. A terminal without mode 2026 can still show the cursor between the writes of a frame.
- No change to the images of the kitty graphics protocol or to the clipboard writes, which go out between frames.
- No configuration field to turn the mode off.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-client`: each frame is one synchronized update, and the restore turns off mode 2026.

## Choices the owner will notice

Claude chose these:

- The client sends mode 2026 with no probe, to each terminal.
- The exit always writes ESC `[?2026l`, also when no frame began. A terminal that does not know the mode ignores it.
- A frame that fails still ends with ESC `[?2026l`, so a failed frame does not leave the terminal waiting.

## Where this differs from the convention of the field

Some programs, such as Neovim, ask the terminal whether it knows mode 2026 before they use it. Others send it with no question. The client takes the second way. The proposal of the mode offers the question, but it does not require it.

## Impact

`crates/mu-tui` (`run.rs`, `screen.rs`) and its tests, the client tests of `crates/mu-cli`, and the architecture page of the terminal client. No change to the server or the API.
