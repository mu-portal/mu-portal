# Proposal

## Why

A player can press Enter on a tab command, and nothing happens. The client says nothing, and the text stays in the editor. This occurs if a world becomes the current world between the last screen that the player saw and the Enter. The first list of the worlds does this at each start of a client.

Issue #749 tracks this change, in Phase 2. It reports the test `a_reply_goes_to_the_world_of_the_tab`, which failed two times on Linux for this reason. The change closes no other issue.

## What Changes

- `tab-next`, a click on a tab and `tab-send` run if the client showed the layout and the tabs that are still on the screen. They no longer need the same current world.
- `tab-send` for the tab of a world that left the list keeps the text in the editor. Before, it gave a warning and cleared the text.
- A new test forces the first list of the worlds between the text and its Enter.
- The test `a_reply_goes_to_the_world_of_the_tab` waits for the current world before it sends a reply, because the page form of a world comes with the list.

## Choices that the owner notices

- A tab command that was lost at the start of a client now runs.
- A pane of one world has other tabs for each world. So a tab command that the player gave for the pane of one world still does nothing in the pane of another world. `tab-next` and a click stay silent there, and `tab-send` gives its warning.
- In a layout with a pane of several worlds and a pane of one world, both with tabs, a new current world still stops the command, because the tabs of the second pane are other ones.
- A new current world with another layout still stops the command, because the layout on the screen is another one.
- If the client knows no world yet, `/tab-next` in a pane with no tab clears the editor after the list arrives, as it does at each other time.
- The warning for a tab of a removed world is now `no world is named beta/bryn, so /tab-send sent nothing`. No key, default or limit changes.

Not tested: the race on a real terminal. The test drives the client model with the order of events that the failures had.

## Differences from the convention of the field

None. The change makes one comparison narrower.

## Not in this change

- `pane-next` and a click on a block of a stack. They have the same silent refusal, and issue #926 holds them. A stack has no id that names what the client showed, so the fix is another one.
- The id of a world in `Seen`. Issue #924 holds it, after #905.
- The two connection tests of issue #919. This cause does not explain them.
- A notice for a silent refusal of a typed command.

## Documentation

The guide of the layouts gets the removed world in its list of the cases in which `tab-send` sends nothing. No command, no verb and no word of the dictionary changes. The change gets one change note of the kind Fixed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-model`: the two requirements that say what a tab command needs of the screen, and the one that says when `tab-send` refuses.

## Impact

`mu-model` (the check before a command), its tests, one test of `mu-tui` and one test of `mu-cli`. The API, the journal, the configuration and the interface of the client model do not change. No new dependency.
