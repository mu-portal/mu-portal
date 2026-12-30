---
name: editor-drafts
mode: full
status: adopted
recall: done
---
# Exploration: editor-drafts

## Problem

Question: How does the unsent text of each editor of the terminal client survive a quit, a crash and a restart of the client?

Why: The owner lost a typed text on 2026-12-28 after an accidental quit (#997, #996). The text lives only in the memory of the client.

If nothing is done: Each quit, crash and closed terminal loses each text that the person did not send.

- K1: The client keeps one draft for each editor of each world, on the device where the person typed it (the owner, 2026-12-28, #997).
- K2: The sync of a draft to other clients is not in this work. It stays in #378.
- K3: The key of a draft holds the id of a world, never its name.
- K4: The format has a version, and a later change of it ships a migration through an existing library.
- K5: No design depends on the id of a device (#906) or decides something that #980, #979, #987 or #981 must undo.
- K6: Only the login string of a game counts as a password. A typed text is no possible password.
- K7: The input history and a draft are two things. The server keeps the history.
- K8: One surface edits a draft at a time, but several surfaces can edit the same draft one after the other before it is sent, such as laptop, phone, iPad, laptop, phone, send (the owner, 2026-12-29, in this exploration). The sync itself stays in #378, and this work must not rule it out.
- K9: A layout can hold more than one editor, so one surface can have several drafts open at one time, also for the same world. Two layouts can have a different number of editors, and editors with other names (the owner, 2026-12-29, in this exploration).
- K10: The person needs a way to list the open drafts and to pull one into a given editor (the owner, 2026-12-29, in this exploration).

## Parts

- The store of the drafts: its place, its format and its key
- When the client writes a draft, and when it removes one
- The start: which draft goes into which editor
- Two clients on one machine
- Drafts with no editor or no world on the screen
- A store that fails

## Facts

| id | fact | source |
|---|---|---|
| F1 | The client holds the text of each editor in `Editors.states`, by a `PaneKey` of an owner (a world id, or no world) and a block name | crates/mu-tui/src/model/editors.rs |
| F2 | The typed text stays in each client. The core `mu-model` holds the histories and the draft behind an open walk of the history, and no read gives that draft without a step | engram k8z6psssy9; crates/mu-model/src/core.rs; crates/mu-model/src/history.rs |
| F3 | The client stores one file on the disk of a device today: `mu/pairing.db` in the data directory, a private SQLite file that `mu-identity::private_file` opens and `rusqlite_migration` moves | crates/mu-remote/src/store.rs; crates/mu-cli/src/joined.rs |
| F4 | Stored data belongs to the server, with the pairing file as the one exception, because it belongs to the device | docs/src/content/docs/contributing/stored-data.md |
| F5 | The guide tells a person to run a second terminal on one machine with `mu client --device side`. Its layout also has an editor with the name `editor`, so both clients have an editor with the same world and the same name | docs/src/content/docs/guides/layouts.md, part "A second screen" |
| F6 | Two clients of one device can run at one time, and nothing on the disk or in the API tells one from the other. The id of a surface is the work of #751 | openspec/specs/device-presence/spec.md, scenario "Two clients of one device"; issue 751 |
| F7 | An editor that the layout does not hold keeps its text in memory, and shows it again when a layout holds the editor. A world that leaves the list keeps its editor text too | crates/mu-tui/src/model/editors.rs; openspec/specs/terminal-client/spec.md, "A world that leaves the list leaves the screen" |
| F8 | A block has a name and no id. `/block-rename` exchanges the editors of the two names | docs/src/content/docs/decisions/ids-and-names.md; crates/mu-tui/src/model/editors.rs `swap` |
| F9 | After a restore, a name of a world can get another id, and a running client moves the editors to it | crates/mu-tui/src/model.rs `follow_moves` |
| F10 | The loop ends on `Effect::Quit` and on the end of the terminal input. The client has no handler for SIGHUP or SIGTERM | crates/mu-tui/src/run.rs; a search for signal in crates/mu-tui/src and crates/mu-cli/src |
| F11 | The client asks a terminal only to disambiguate escape codes, not to report event types, and drops only a release. So a repeat of a held key counts as a press, and a held Ctrl+D quits | crates/mu-tui/src/screen.rs:149; crates/mu-tui/src/update.rs:375 |
| F12 | `mu-tui` can name only `mu-config` and `mu-model`, and `mu-cli` only composes | crates/mu-cli/tests/workspace_boundary.rs; docs/src/content/docs/contributing/workspace.md |
| F13 | The change `key-arguments`, which #996 waits for, is archived | openspec/changes/archive/2026-12-29-key-arguments |
| F14 | The design of `client-model` plans the later sync: the live text stays in each client, the client gives `mu-model` a copy, a draft goes to the server as one more effect, and a draft of another client comes in as one more input | openspec/changes/archive/2026-12-17-client-model/design.md, D18 |
| F15 | While a walk of the history is open, a saved draft is the text of the walk and not the text on the screen | openspec/changes/archive/2026-12-17-client-model/design.md, D18 |
| F16 | #378 is open and has open questions: where a draft lives, what idle means, two clients that change one draft, the size, and how long the server keeps it. A surface on another device needs the ids of #906 and #751 | issues 378, 751 and 906 |
| F17 | `lock_file` in `mu-core` takes an advisory lock with the standard library and reports a lock that another process holds. `mu-core` depends on `mu-config`, and `mu-model` cannot name `mu-core` | crates/mu-core/src/lock.rs; crates/mu-cli/tests/workspace_boundary.rs |
| F18 | A restore of a backup can give the name of a world another id, and gives a world of the backup the id that the backup holds. The client learns of a move only while it runs, from the snapshot | docs/src/content/docs/decisions/ids-and-names.md; crates/mu-tui/src/model.rs `follow_moves` |
| F19 | One device can join several servers, and all clients of the device use one data directory | crates/mu-remote/src/store.rs; crates/mu-cli/src/journal.rs `data_dir` |
| F20 | Text typed with no current world goes to the first current world, below the text that its editor holds | crates/mu-tui/src/model/editors.rs `give_to` |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The system frees the lock of a file when its process ends, also after a kill | A draft of a dead client stays in use for ever | tested | On macOS, a second process could not take the lock while the holder ran, and could take it after `kill -9`. Linux uses the same call and gets a test in the change | none: the test of the change holds it |
| A2 | All clients of a device on one server use one data directory | A client does not see the drafts of the other one, and no draft is overwritten | tested | `data_dir` reads only `XDG_DATA_HOME` and `HOME` | none: the code holds it |
| A3 | The data directory is on a file system with working locks, as SQLite needs too | Two clients can take one draft, and one overwrites the other | accepted | The pairing file and the journal need the same | none: it holds for each SQLite file of mu |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What does a client restore when two clients run on one machine? | Each running client keeps its own drafts. An editor gets the newest draft that no running client holds, as C7 says. An older one waits for the next client | operator | yes | yes | yes |
| C2 | What identifies a draft? | An id of its own, which stays through edits, restarts and moves. The id of the world and the name of the editor are fields. A send or a clear ends the draft, and the next text is a new draft | operator | yes | no | yes |
| C3 | Where do the drafts live, and which way do they take? | They go through the core `mu-model`, and a private file `mu/drafts.db` on the device keeps them. The file stays when the server later holds drafts too | operator | yes | no | yes |
| C4 | What happens to a draft whose editor or world is not on the screen? | It stays with no time limit and no notice, and comes back when the editor or the world does | operator | no | yes | yes |
| C5 | How many changes, and in which order? | A change for each issue: #997 first, then the list of the drafts, then #996 | operator | no | no | yes |
| C6 | Does this work build the sync, a count of versions or a message channel between clients? | No. The sync is the work of #378, and its requirement and a proposal are in a comment there | operator | no | no | yes |
| C7 | When does a client take a draft? | When its layout first shows that editor for that world, and not at the start for each editor. It then gets the newest draft of that world and that editor name that no running client holds. So a layout with fewer editors leaves the other drafts free | operator | yes | yes | yes |
| C8 | When does the client save? | About 1 second after a change, at most once a second while the person types, and at each quit | operator | no | yes | yes |
| C9 | When does a send end the draft? | When the core takes the text, and not at the answer of the server. A crash between the two can lose the text, and the queue of sends is the work of #156 | operator | no | yes | yes |
| C10 | Where is the cursor after a restore? | At the end of the text. The place of the cursor is not stored | operator | no | yes | yes |
| C11 | How large can a draft be? | At most 1 MiB. The client does not save a larger one, and gives one warning | operator | no | yes | yes |
| C12 | What happens if the file cannot be opened or written? | The client starts and works, gives one warning that it does not save drafts, and never deletes or replaces the file | operator | no | yes | yes |
| C13 | Does this work build the list of the open drafts and the pull into an editor? | No. It gets an issue and a change of its own, after #997 and before #996 | operator | no | yes | yes |
| C14 | How does a client know that another one still runs? | Each client holds the lock of a lock file of its own, and its drafts name that client. A draft is free if its client left it at the end, or if the lock of its client can be taken. The check and the take are one transaction | agent | no | no | yes |
| C15 | Which crate holds the store? | A new crate for the drafts below `mu-model`, which uses `private_file` of `mu-identity`. The core performs the saves, so the later Mac app uses the same way. `lock_file` moves from `mu-core` to `mu-config`, and `mu-core` uses it there | agent | no | no | yes |
| C16 | What happens to text that the person typed in an editor before its draft came? | The draft comes first, and the typed text goes below it, as F20 does today | agent | no | yes | yes |
| C17 | What happens to a draft of a world that got another id while no client ran, or that was removed? | It stays saved under the old id and shows in no editor. The list of the drafts (#1019) reaches it | agent | no | yes | yes |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C1 | One row for each world and editor, the last writer wins | none | F5 shows that two clients then overwrite each other |
| C1 | Each running client keeps its own drafts, and a free one goes to the next client | A1, A2, A3 | croft, P1 |
| C1 | The drafts belong to the name of the device | none | F5. A name can change, and the page ids-and-names asks for ids |
| C2 | The key is the world, the editor and the client | none | F6, F8. A move to another client then changes the key |
| C2 | An id for each draft, with the world and the editor as fields | none | K8, F14 |
| C3 | A private file on the device, through the core | A3 | F3, F14 |
| C3 | The server holds the drafts, with no file on the device | none | F16. A text typed while the server is out of reach is lost at a quit |
| C7 | A client takes each free draft at its start | A1 | K9. A layout with fewer editors then holds drafts that it cannot show |
| C7 | A client takes a draft when its layout first shows the editor | A1 | K9 |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The id of a world | An id does not change, so a rename of the world changes nothing | A running client moves the draft to the new id. With no running client, C17 holds | A backup that a second server restores gives the same id there, so the draft shows for that same world on both servers | not supported: mu has no merge of worlds | A world that is added again gets a new id, and C17 holds |
| N2 | The name of an editor | A running client moves its own drafts with `/block-rename`. Each other draft keeps the old name until a layout has it or the list reaches it | not supported: a block has no other place that a draft names | Each layout can have an editor of that name, and C7 says which client gets the draft | not supported: mu has no merge of blocks | A new block of the same name shows the draft |
| N3 | The id of a draft | An id does not change | A take by another client keeps it | not supported: a copy of the file is a copy by hand | not supported: no draft joins another one | A new text is a new draft with a new id |
| N4 | The id of a running client | An id does not change | not supported: it lives as long as its process | not supported: each process makes its own | not supported: no two clients join | Each start makes a new one, and the drafts of the old one are free |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Several running programs keep unsaved text and restore it after a crash | borrow | hot exit restore unsaved buffers multiple windows backup per workspace design editor | https://docs.croft.software/docs/LAYOUT.html | One backup for each process, a restore only from a dead one, the newest first, and the older one waits. It tells a dead process by its pid and start time. A lock needs neither |
| P2 | Unsaved text in a database, written while the person types | borrow | hot exit restore unsaved buffers multiple windows backup per workspace design editor | https://github.com/zed-industries/zed/pull/13546 | SQLite, a limit on the writes and a last write at the quit. We take the same three, with one second |
| P3 | A private SQLite file with a format and a migration | adopt | none: the workspace has it | https://github.com/mu-portal/mu-portal/blob/main/crates/mu-identity/src/private_file.rs | `private_file`, `rusqlite` and `rusqlite_migration` do this for the pairing file |

## Walkthrough

1. The person runs `mu client`. The layout has the editors `editor` and `notes`. Both are empty, and no file `mu/drafts.db` exists.
2. The person types `The rain comes in` in `editor` and `ask Bob` in `notes`. About a second later both are in the file. Nothing shows on the screen.
3. The terminal closes. The person runs `mu client` again. `editor` holds `The rain comes in` and `notes` holds `ask Bob`, each with the cursor at the end. No notice shows.
4. The person sends the text of `editor`. The editor is empty, and its draft is gone. `notes` keeps its text.
5. A second terminal runs `mu client --device side`, whose layout has only `editor`. Its editor is empty, because the first client holds both drafts. The person types `brb` there.
6. Both clients quit. `mu client --device side` starts first. Its `editor` gets `brb`. It does not take the draft of `notes`.
7. `mu client` starts. `notes` holds `ask Bob`, and `editor` is empty.
8. The disk is full. The client goes on, and the alert bar shows one time: `mu does not save the drafts of the editors: <reason>`.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A crashed client keeps its drafts in use for ever | tested | A1 |
| R2 | Two clients that start together take the same draft | designed-out | C14: the check and the take are one exclusive transaction |
| R3 | A slow disk makes the typing slow | designed-out | The save runs outside the loop of the screen, at most once a second (C8) |
| R4 | A sent text comes back as a draft after a crash, and the person sends it again | designed-out | C9: the draft ends when the core takes the text |
| R5 | A crash after a send loses the text | accepted | The owner accepted C9 |
| R6 | After two clients closed, the first one to start gets the newest draft of the editor, also if the other one typed it | accepted | The owner accepted C1. The id of a surface (#751) can end it |
| R7 | A saved draft that no editor shows is out of sight | accepted | The owner accepted C4 and asked for the list, #1019 |
| R8 | A damaged file loses the drafts | accepted | The owner accepted C12: the client goes on, and the file keeps its bytes |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C1, C2, C7, C14, A1 to A3, N1 to N4, F17 to F19 | O1, O2 |
| old-data | F1, F3, C3. No build stored a draft, so no old data exists. Format 1 is the first format | none |
| evidence | A1 with its run, A2 with `data_dir`, C1 to C13 against the conversation | none |
| cells | C1 to C17. C3 and C2 are hard because they fix the format | none |
| undecided | The walkthrough, R1 to R8, `editors.rs` | O3 |
| unasked | K1 to K10 against C1 to C17. C15 adds a crate, because the edges leave no other place below the core | none |
| prior-art | P1 to P3 against the opened pages and `private_file.rs` | none |
| contradiction | C1 against C7, C4 against C17, K7 against F15 | O4 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C1 | A restore of a backup while no client runs can give a world another id, and its draft then shows in no editor | accepted | F18. The owner accepted it on 2026-12-29. The draft stays saved, and C17 and #1019 reach it | yes |
| O2 | C14 | A client that is about to take its lock looks dead to another one, which then takes its drafts | fixed | C14: a client takes its lock before it writes its first row, and nobody looks at a lock that no row names | no |
| O3 | C7 | The editor can hold text before its draft comes, and no choice said which text wins | fixed | C16 | yes |
| O4 | C1 | C1 said that a start takes the drafts of all editors, and K9 needs the opposite for a smaller layout | fixed | C7, which the owner accepted | yes |

## Not yet specified

None.
