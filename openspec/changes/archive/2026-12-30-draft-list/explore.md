---
name: draft-list
mode: full
status: adopted
recall: done
---
# Exploration: draft-list

## Problem

Question: How does a person see the open drafts of a device, and pull one of them into an editor?

Why: A draft shows only in an editor of its own name in its own world. A layout with other editors, a removed world and a second client each leave drafts that no editor shows (the owner, 2026-12-29, #1019).

If nothing is done: Such a draft stays in the file, and the person cannot reach it.

- K1: The list is a modal with a filter for the current world, a named world or all worlds. It starts with the current world (the owner, 2026-12-29).
- K2: A pull goes into the editor with the input focus and keeps the id of the draft. A pull from another world is possible (the owner, 2026-12-29).
- K3: A draft that another running client holds cannot be pulled. A key deletes a draft. No default key opens the list (the owner, 2026-12-29).
- K4: The drafts of other devices stay in #378.
- K5: Each key binding is configurable, and `default-keys.toml` is the one source. No decision here binds #979, #987 or #981.
- K6: The change also settles #1034, the rule for the warning about the drafts.

## Parts

- The read of the drafts from the store, and the pull and the delete in it
- The interface of the core
- The modal: its rows, its filter, its search text and its keys
- The entry that opens it and its argument
- The rule for the warning (#1034)

## Facts

| id | fact | source |
|---|---|---|
| F1 | The store has `open`, `take`, `put` and `end`. Nothing reads all drafts, frees a held draft or takes a draft by its id | crates/mu-drafts/src/lib.rs |
| F2 | A draft holds the id of its world and no name | crates/mu-drafts/src/lib.rs `FORMAT_1` |
| F3 | The client has a name only for a world that the server lists. After a restart, a removed world has no name in the client | crates/mu-model/src/state/session.rs `name_of` |
| F4 | One drafts file serves all servers of the device, so an unknown id can also be a world of another server | crates/mu-cli/src/client.rs:193 |
| F5 | The history search is a modal next to the editor: the newest row at the bottom, the search row below it, at most 10 rows, and typed text that covers the whole text | openspec/specs/history-search/spec.md; crates/mu-tui/src/history_search.rs |
| F6 | One key table `[keys.modal]` serves the help, the history search and the search view. One key names one entry there. Tab runs `search-kind-next`, and Ctrl+W, Ctrl+X and Delete are free | crates/mu-config/src/default-keys.toml |
| F7 | A typed command empties the editor before its entry runs. So with a text in the editor, only a key or the list of commands can open the list | crates/mu-tui/src/update.rs `submit` |
| F8 | An editor that the layout does not show keeps its text in the memory of the client, and this client holds its draft | crates/mu-tui/src/model/editors.rs |
| F9 | The core gives one text for a failed read and for a failed write: `the drafts are not saved` | crates/mu-model/src/state/drafts.rs |
| F10 | A held key looks like several presses to the client | crates/mu-tui/src/screen.rs; the record of editor-drafts, F11 |
| F11 | The dictionary has eleven groups of entries, `list` and `delete` are verbs of it, and `draft` is no noun of it | crates/mu-tui/src/dictionary.rs |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A read of the whole texts of all drafts is fast enough for a list that opens on a command | The list opens late, and the core has to load only the start of each text | tested | A read of 1000 drafts of 10,000 bytes from SQLite took 18 ms on the development machine, and the read runs outside the loop of the screen | none: the design holds it |
| A2 | The thread of the file runs the steps in the order of the calls, so a save before a list or a pull is in the file when that step runs | The list shows an old text, or a pull leaves an old text behind | tested | `DraftFile` has one channel and one thread, and `Writer::run` runs one step at a time | none: the code holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Where does the text of the editor go when a draft is pulled into it? | It stays a draft of its own world and editor name, and it is in the list. The pulled draft gets the world and the name of the editor, and keeps its id | operator | no | yes | yes |
| C2 | Does the list show the drafts of the other editors of the same client? | Yes. A pull moves the text, so the other editor is empty after it. `in use` means only another running client | operator | no | yes | yes |
| C3 | How does a delete work? | Ctrl+X asks in the row, only Enter deletes, and any other key keeps the draft. A second Ctrl+X does not confirm | operator | no | yes | yes |
| C4 | Which key steps through the worlds? | Ctrl+W: the current world, all worlds, then each other world with drafts | operator | no | yes | yes |
| C5 | When does the client warn about a save that failed? | One time, and again only after a write changed the file and no failed write is left | operator | no | yes | yes |
| C6 | What does the client say about a read that failed? | `a stored draft did not load`, with the reason. A later save does not remove it | operator | no | yes | yes |
| C7 | What does a quit write to stderr? | One line whenever a text is not saved, also if the person saw the warning before. Nothing if there is nothing to save | operator | no | yes | yes |
| C8 | Where is the list, and in which order? | Next to the editor, as the history search. The newest draft is at the bottom, next to the search row | agent | no | yes | yes |
| C9 | What does the list show for a world that the server does not list? | `unknown world` and the last 8 characters of its id | agent | no | yes | yes |
| C10 | What are the names of the entries? | `draft-list`, `draft-next-world` and `draft-delete`, in the group of the editor | agent | no | yes | yes |
| C11 | What does a delete of a draft of another editor of this client do to that editor? | The editor becomes empty. If its text changed since the list was read, it keeps the text | agent | no | yes | yes |
| C12 | What happens with no current world? | The list starts with all worlds, and a pull gives a warning, because an editor with no world saves nothing | agent | no | yes | yes |
| C13 | What happens if a draft is gone or in use at the pull or the delete? | Nothing changes, a warning says so, and the list loads again | agent | no | yes | yes |
| C14 | What happens if the text of the editor cannot be saved at the pull? | The pull does not happen, and a warning says why. No text is lost | agent | no | yes | yes |
| C15 | Which part does the list, the pull and the delete? | `mu-drafts` runs each one in one exclusive transaction, and the core gives them to each client. The format of the file stays | agent | no | no | yes |
| C16 | Does this work show the drafts of other devices? | No. #378 holds that | operator | no | yes | yes |
| C17 | Does the typed text search only the texts of the drafts? | Yes, the whole text of each one, with the rule of the history search | agent | no | yes | yes |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C1 | The old text stays a draft of its own place | A2 | the owner, 2026-12-29 |
| C1 | The two drafts trade places | A2 | #1019. A text of one world then becomes a draft of another world |
| C1 | Refuse the pull while the editor holds text | none | P1 |
| C3 | One key deletes at once | none | P2. Nothing brings the draft back |
| C3 | A key asks and Enter deletes | none | the owner, 2026-12-29 |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The id of a world in a draft | An id does not change. The list shows the present name | A running client maps an old id to the new one, and the list uses the same map. A pull writes the id of the world of the editor | A backup on a second server has the same ids, so the list there gives the name | not supported: mu has no merge of worlds | The new world has a new id, so the draft shows under `unknown world`, and a pull brings it back |
| N2 | The name of an editor in a draft | Each free draft keeps the old name. The list shows it, and a pull writes the present name | not supported: a block has no other place that a draft names | Each layout can have an editor of that name, and the draft goes to the one that takes it first | not supported: mu has no merge of blocks | A new editor of the name gets the newest free draft |
| N3 | The id of a draft | An id does not change | A pull keeps it | not supported: no function copies a draft | not supported: no draft joins another one | A text after a send or a delete is a new draft with a new id |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | A restore of a stored text into an input that holds text | borrow | terminal chat or coding client feature that stashes unsent prompt drafts, with a list or picker to restore a stashed draft into the input and delete one | https://github.com/sagmans/dsh-tui | Its rule is that a restore never loses the unsent text, and it refuses the restore for that. We keep the rule, and store the old text in place of a refusal |
| P2 | A list of stored texts with a scope, a search and a delete | borrow | terminal chat or coding client feature that stashes unsent prompt drafts, with a list or picker to restore a stashed draft into the input and delete one | https://github.com/hkay-dev/OhMyStash | One key changes the scope, typed text searches in the scope, and an item that another session changed gives a message and a reload. We take these three. It deletes with one key, and we ask |
| P3 | A list next to the editor that typed text narrows | adopt | none: the workspace has it | https://github.com/mu-portal/mu-portal/blob/main/crates/mu-tui/src/history_search.rs | The history search has the place, the rank and the row of this list |

## Walkthrough

1. The person runs `mu client`. The current world is `Harbor`, and the editor `editor` holds `Half a pose`.
2. The person opens the list of commands and runs `draft-list`. A command that they type would replace the text in the editor, and the text is still there.
3. The list opens above the editor:

   ```text
   ╭ Drafts: Harbor ───────────────────────────╮
   │ editor   3 d ago   @mail bob=About Friday… │
   │ say      in use    Good evening, all…      │
   │ notes    2 h ago   The rain comes in off…  │
   │ > type to find     3 more in other worlds  │
   ╰───────────────────────────────────────────╯
   ```

4. The person presses Ctrl+W. The title is `Drafts: all worlds`, and each row also names its world. Two rows say `unknown world F6G7H8J9`.
5. The person types `rain`. One row is left, and Enter pulls it. The list closes, and `editor` holds `The rain comes in off…` with the cursor at the end.
6. The person sends the text. The editor is empty. They run `/draft-list`, and the newest row is `Half a pose`. Enter brings it back.
7. The person opens the list again, selects the old `@mail` and presses Ctrl+X. The row shows `Enter deletes this draft, any other key keeps it`. Enter deletes it, and the list stays open.
8. The person selects the row that says `in use` and presses Enter. Nothing changes, and a warning says that another client uses the draft.
9. The person runs `/draft-list Garden`. The list shows the drafts of `Garden`.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A pull loses the text of the editor | designed-out | C1, C14: the text is saved first, and one transaction frees it and gives the other draft |
| R2 | Two clients pull one draft at the same time | designed-out | C15: the check of the holder and the change are one exclusive transaction |
| R3 | A failed write of a deleted draft writes it again later | designed-out | A delete that works also drops each failed write of that draft |
| R4 | The next start gives the editor the old text and not the pulled one | designed-out | The pull gives the pulled draft a later time than each other draft of its place |
| R5 | A text comes into the editor between the pull and its answer | designed-out | It goes below the pulled draft, as a text that is typed before a draft comes |
| R6 | A person deletes a draft by accident | designed-out | C3 |
| R7 | The list of many drafts opens late | tested | A1 |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C1, C2, C11, A1, A2, N1 to N3, `Writer::run` | O1, O2 |
| old-data | F1, F2, C15. The format stays, and each draft of format 1 is in the list | none |
| evidence | A1 with its run, A2 with the code, C1 to C7 against the conversation | none |
| cells | C1 to C17. No choice changes the format, so each one can change later | none |
| undecided | The walkthrough, the parts, `editors.rs`, `run.rs` | O3 |
| unasked | K1 to K6 against C1 to C17. C5 to C7 come from #1034, which the owner put into this work | none |
| prior-art | P1 and P2 against the opened pages, P3 against the file | none |
| contradiction | C1 against #1019, C3 against F6, C6 against F9 | O4 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C2 | The file can hold an older text than another editor of this client, for example over 1 MiB, so a pull from the file loses the difference | fixed | A pull of a draft of this client moves the text that its editor holds | no |
| O2 | R3 | A failed save of a draft stays in memory and runs again after a delete | fixed | R3 | no |
| O3 | C7 | A text over 1 MiB is not saved either, and no choice said what a quit does with it | fixed | C7 covers each text that is not saved, so the line names that editor | no |
| O4 | C6 | A file that does not open fails the read and each write, so two warnings would name one cause | fixed | A file that does not open gives only the warning about the saves. C6 is for a read of an open file | no |

## Not yet specified

None.

