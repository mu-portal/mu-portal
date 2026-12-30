# Proposal

## Why

A draft shows only in an editor of its own name, in its own world. So a draft of an editor that the layout does not have, of a removed world or of a second client stays in the file, and the person cannot reach it. Issue #1019 tracks this change, in Phase 2, and the change closes it. The change also closes #1034, the rule for the warning about unsaved drafts.

## What Changes

- The entry `draft-list` opens a list of the drafts of this device, next to the editor. It shows the current world, one named world or all worlds.
- Enter pulls the selected draft into the editor with the input focus. The text that this editor held stays a draft.
- The entry `draft-next-world` steps the list through the worlds, and `draft-delete` deletes the selected draft after a confirm.
- The client warns about unsaved drafts by one rule. A stored draft that did not load has a warning of its own.
- A quit writes a line to stderr whenever a text is not saved, also after an earlier warning.

## Choices that the owner notices

- `/draft-list` starts with the current world, `/draft-list <world>` with that world, and `/draft-list *` with all worlds. The entry has no default key. A typed command replaces the text of the editor, so with a text in the editor the person opens the list from the list of commands or with a key of their own.
- In the list, Ctrl+W steps to the next world, and Ctrl+X asks for the delete of the selected draft. Only Enter then deletes it. Any other key keeps it. The person can bind other keys.
- The newest draft is at the bottom, as in the history search. Typed text searches the whole text of each draft.
- A pull moves a draft. The pulled draft gets the world and the name of the editor, and keeps its id. The old text of the editor stays a draft of its own world and editor, in the list. It does not come back into the editor on its own before the next start of a client.
- The list also shows the drafts of the other editors of the same client. A pull or a delete of one empties that editor.
- A draft that another running client holds shows `in use`. The client does not pull or delete it.
- If a draft is gone or in use at the pull or the delete, nothing changes, a warning says so, and the list loads again.
- If the text of the editor is not saved, for example because it is over 1 MiB, the pull does not happen, and a warning says why.
- A world that the server does not list shows as `unknown world` with the last 8 characters of its id.
- With no current world, the list starts with all worlds. A pull then gives a warning, because an editor with no world saves nothing.
- With no room next to the editor, the list does not open, and a warning says so.
- After a warning about a failed save, the next one comes only after a write changed the file and no failed write is left.

Not tested: a file with many thousands of drafts.

## Differences from the convention of the field

- Many lists of stored texts delete with one key. mu asks, because nothing brings a draft back.
- Some tools refuse a restore into an editor that holds text, or replace the text. mu stores the text as a draft and then restores.
- In many programs, Ctrl+W deletes a word of a search text. In this list, it steps through the worlds.

## Not in this change

- The drafts of other devices (#378).
- A pass over the default keys (#979), and the hints of the main keys of each place (#987).
- The confirm of a quit (#996).
- An undo of a delete.

## Documentation

The three new entries add the noun `draft` to the dictionary of the commands, in the group `Editor`. The verbs `list`, `next` and `delete` exist. These pages change: the command reference `guides/commands.md`, the guide `guides/client.md`, the entry "draft" of the glossary, the decision page Command names, `contributing/stored-data.md`, `contributing/tui-style.md`, and the page `architecture/terminal-client.mdx`. The change gets a change note of the kind Added and one of the kind Fixed.

## Capabilities

### New Capabilities

- `draft-list`: the list of the drafts of a device, its filter, and the pull and the delete of a draft.

### Modified Capabilities

- `editor-drafts`: a pull moves a draft from one editor to another, and the client warns about unsaved drafts by one rule.
- `client-model`: the core lists, pulls and deletes drafts for a client, and says which text is not saved.
- `client-overlay`: the list of the drafts has the same place, size, backdrop and scroll as the history search.
- `history-search`: the key that opens the search has a requirement of its own. It still moves the selection up if `[keys.modal]` binds it to an entry of the list of the drafts. Each other key of such an entry does nothing there.

## Impact

- `crates/mu-drafts`, `crates/mu-model`, `crates/mu-tui`, and the names and the default keys of the entries in `crates/mu-config`.
- The docs pages above.
- No change of the format of the drafts file, of the API of the server or of a configuration file that exists. No new crate.
