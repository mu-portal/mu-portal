# Proposal

## Why

The text of an editor lives only in the memory of the terminal client. A quit, a crash or a closed terminal loses each text that the person did not send, and the owner lost one on 2026-12-28. Issue #997 tracks this change, in Phase 2, and the change closes it.

## What Changes

- The client saves the unsent text of each editor of each world, its draft, in a private file on the device: `mu/drafts.db` in the data directory.
- When an editor of a world first shows, it gets its draft back.
- Two clients on one machine keep their own drafts. A client never takes a draft that another running client holds.
- A draft ends when the person sends or clears the text.
- Each draft has an id of its own, so that a later change can list the drafts (#1019) or sync them (#378).

## Choices that the owner notices

- After a restart, each editor shows its text again, with no notice. The cursor is at the end of the text. The undo steps of the editor do not come back.
- The client saves about 1 second after a change, at most once a second while the person types, and at each quit. A crash or a closed terminal can lose the last second.
- A quit waits for the last save, for at most 2 seconds.
- The draft ends as soon as the client takes a send. If the client crashes before the server answers, that text can be lost.
- An editor takes the newest free draft of its world and its name. If two clients quit, the first one to start gets the newest draft, also when the other client typed it. The older one waits for the next client.
- A draft shows only in an editor with its name. If no layout has that editor, or the world is gone, the draft stays saved with no time limit and no notice. No command shows it until #1019.
- If a world gets another id, only the drafts that a running client holds move with it. Each other draft stays under the old id and does not show. A restore of a backup can do this. In the same way, a rename of an editor moves the drafts that the running clients with that layout hold, and a free draft keeps the old name. If the person renames an editor in the arrange mode and quits without a save of the layout, its draft has the new name and does not show.
- A step through the history with Up, Down or Ctrl+R changes no draft. If the person edits the entry on the screen, that text is the draft from then on.
- Text that the person types before the draft comes goes below the draft.
- A text of more than 1 MiB is not saved, and a warning says so. The last smaller text of that editor stays saved.
- If the file cannot be opened or written, the client works as before and shows one warning. It never deletes or replaces the file. It tries a failed write again with the next write and at the quit.
- Text typed with no current world is not saved. It goes to the first current world, as today, and is saved from then on.

Not tested: a power loss, and a data directory on a network file system.

## Differences from the convention of the field

- Many editors ask at a quit whether to save. mu saves with no question, as editors with a hot exit do.
- A chat client usually has one draft for each conversation. mu has one for each editor of a world.

## Not in this change

- A list of the open drafts, and the pull of a draft into an editor (#1019).
- The sync of a draft to another device (#378).
- The confirm of a quit (#996).
- The keep of a sent text that the server did not answer (#156).
- An id for a surface or a device (#751, #906).

## Documentation

The glossary gets the entry "draft". The guide `guides/client.md` tells what the client saves. The page `contributing/stored-data.md` names the file as a second exception to the rule that only the server writes stored data. The pages about the crates and the layers name the new crate. No command, verb, key or word of the dictionary changes, so the command reference and the decision page Command names stay as they are. The change gets one change note of the kind Added.

## Capabilities

### New Capabilities

- `editor-drafts`: what the client saves of the unsent text of its editors, when it comes back, and which client gets it.

### Modified Capabilities

- `client-model`: the core saves and finds the drafts for a client, and a change can name the drafts.

## Impact

- A new crate `crates/mu-drafts`, which opens the file. `mu-model` depends on it.
- `crates/mu-model`, `crates/mu-tui`, and the start of the client in `crates/mu-cli`.
- `lock_file` moves from `crates/mu-core` to `crates/mu-config`.
- The test of the workspace rules, the architecture model and the docs pages above.
- No change of the API of the server, of a configuration file or of a stored format that exists. No new third-party crate.
