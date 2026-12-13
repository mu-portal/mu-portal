# Proposal

## Why

The GitHub issue #475 tracks this change. The change does the first item of the issue only, so it does not close it. While the client loads the journal, it drops typed text and pastes with no notice. If you type across the end of the load, the editor holds only the last part of your line, and Enter sends that part to the world in focus. If the lost part was `page X=` or `whisper X=`, private text goes to the room.

## What Changes

- At the end of a load that dropped typed text or a paste, a warning says so.
- The first send of the editor in focus after such a load does not send. The editor keeps its text, a warning says why, and the next send goes to the world.

## Not in this change

- The other items of #475: the cause of a journal that the server cannot read, a server that hangs, and a short notice that ends while the box hides it.
- The client does not keep the dropped text, and it does not put it back.
- No change to the keys that act during a load, and none to the box.
- No configuration field and no new entry.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-client`: a notice and a held send after a catch-up that dropped text.

## Choices the owner will notice

The owner chose this on 2026-12-13, in clarify.md:

- A notice alone is not enough, so the client also holds the send.

Claude chose these:

- Dropped text is a paste with at least one character, or a key that types a character and runs no entry. Enter, Backspace, the arrows, keys with Ctrl or Alt, and the mouse do not count, and neither does a step of a key sequence.
- The hold also applies when the editor is empty, or holds a text from before the load.
- A command, such as `/quit`, is not held, and it does not end the hold.
- The hold has no time limit. It ends at the first send that it stops.
- The hold belongs to the editor that had the focus. A send in another world goes, and leaves the hold.
- One hold stops one send, also with two loads before it.

## Where this differs from the convention of the field

Many MUD clients keep the input line open while they load, so no text is lost. `mu` drops input during the load, which the change `replay-draw-once` decided.

## Impact

`crates/mu-tui` (`update.rs`, `catch_up.rs`, `model.rs`) and its tests, and the page `docs/src/content/docs/guides/client.md`. No change to the server or the API.
