# Proposal

## Why

A player can press Enter on a tab command, and nothing happens. The client says nothing, and the text stays in the editor. This occurs if a world becomes the current world between the last screen that the player saw and the Enter. The first list of the worlds does this at each start of a client.

Issue #749 tracks this change, in Phase 2. It reports the test `a_reply_goes_to_the_world_of_the_tab`, which failed two times on Linux for this reason. The change closes no other issue.

## What Changes

- `tab-next`, a click on a tab and `tab-send` run if the client showed the layout and the tabs that are still on the screen. They no longer need the same current world.
- A new test forces the first list of the worlds between the text and its Enter.
- The test `a_reply_goes_to_the_world_of_the_tab` waits for the current world before it sends a reply, because the page form of a world comes with the list.

## Choices that the owner notices

- A tab command that was lost at the start of a client now runs.
- A pane of one world has other tabs for each world. So a tab command that the player gave for the pane of one world still does nothing in the pane of another world. `tab-next` and a click stay silent there, and `tab-send` gives its warning.
- A new current world with another layout still stops the command, because the layout on the screen is another one.
- If the client knows no world yet, `/tab-next` in a pane with no tab clears the editor after the list arrives, as it does at each other time.
- No key, default, limit or text of a notice changes.

Not tested: the race on a real terminal. The test drives the client model with the order of events that the failures had.

## Differences from the convention of the field

None. The change makes one comparison narrower.

## Not in this change

- `pane-next` and a click on a block of a stack. They have the same silent refusal, and a follow-up issue holds them. A stack has no id that names what the client showed, so the fix is another one.
- The id of a world in the client model. Issue #905 holds it, and #749 blocks it.
- The two connection tests of issue #919. This cause does not explain them.
- A notice for a silent refusal of a typed command.

## Documentation

No page changes. The guide of the layouts says that `tab-send` sends nothing if the tab on the screen changed first, and that stays true. No command, no verb and no word of the dictionary changes. The change gets one change note of the kind Fixed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-model`: the two requirements that say what a tab command needs of the screen.

## Impact

`mu-model` (the check before a command), its tests, one test of `mu-tui` and one test of `mu-cli`. The API, the journal, the configuration and the interface of the client model do not change. No new dependency.
