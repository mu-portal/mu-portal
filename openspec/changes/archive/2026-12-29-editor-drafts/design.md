# Design

## Context

See `proposal.md` for the reason and `explore.md` for the choices of the owner. These facts shape the design:

- The live text of an editor is in `mu-tui`, in `EditorState`, by a world and a block name. `Editors::swap` and `Editors::move_world` move a whole state after a rename and after another id of a world.
- `mu-model` is the interface that the later Mac app shares. It is a state that takes inputs and gives effects, and `drive` performs the effects. A call of a client waits for nothing.
- The crate rules let `mu-tui` name only `mu-config` and `mu-model`, and `mu-cli` only composes.
- `private_file` of `mu-identity` opens a private SQLite file with a format, a migration and a copy before the migration.
- The core holds the draft of a walk through the history, one walk for each world. A world can have several editors, so the core cannot say which editor the walk belongs to.

## Goals / Non-Goals

**Goals:**

- One path for the terminal client and the later Mac app.
- A format that a list of the drafts (#1019) and a sync (#378) can use with no new meaning of a column.

**Non-Goals:**

- No interface for the list. #1019 adds it.
- No count of versions of a draft. It has no meaning before a server holds drafts.

## Decisions

### D1: The new crate mu-drafts owns the file

`mu-drafts` holds one type, `DraftStore`, with blocking functions: `open`, `take`, `put` and `end`. It depends on `mu-identity` for `private_file`, on `mu-config` for `BlockName` and the lock, and on `mu-client` for `WorldId`. `mu-model` depends on it.

Alternatives: a module of `mu-model` puts SQLite into the crate of the screen rules. A module of `mu-cli` needs a trait between it and the core, and only one implementation would ship. `mu-remote` is the transport over iroh, and a draft has nothing to do with it.

A cost: `mu-model` then links the crates of `mu-identity`, such as `iroh`. The binary links them already, and the Mac app needs them for the pairing.

### D2: The format 1

The file is `mu/drafts.db` in the data directory of `data_dir`, beside `pairing.db`. Its `application_id` is the bytes `mudr`.

```sql
CREATE TABLE IF NOT EXISTS drafts (
    id TEXT PRIMARY KEY NOT NULL,
    world_id TEXT NOT NULL,
    editor TEXT NOT NULL,
    text TEXT NOT NULL,
    changed_ms INTEGER NOT NULL,
    holder TEXT
) STRICT;
```

`id` and `holder` are ULIDs. `holder` is the id of the client process that holds the draft, or null. `changed_ms` is the clock of the client in milliseconds since the Unix epoch. It orders the drafts on one device only.

The stored-data page asks for four things. The file is new, so no old format exists. The library is `rusqlite_migration`, with one list in `mu-drafts`. `private_file` makes the copy before a later migration. A test opens a file of the format 1 from the repository, so that a later build that cannot read it fails.

### D3: A lock file tells whether a holder runs

At the open, a client makes an id for its run. It makes `mu/drafts.locks/<id>`, takes its lock with `lock_file`, and keeps the lock to the end of the process. The system frees the lock at each end of the process, also at a kill.

One exclusive transaction of SQLite holds each of these steps, so no other client sees a half of one:

- The open: make and lock the own lock file. For each other lock file whose lock is free, set the `holder` of its drafts to null and delete the file.
- `take`: read the drafts of the world and the editor, the newest first. Of two drafts with the same time, the one with the higher id is the newer one. Take the first one whose `holder` is null or whose lock file is missing or free. Write the own id as its `holder`.

`put` gets the time as a value, so a test sets it.

`lock_file` moves from `mu-core` to `mu-config`, because `mu-drafts` cannot name `mu-core`. Its users in `mu-core`, `mu-cli` and `mu-server` name the new path.

Alternative: the process id and its start time, as croft does. The system can give the process id to another program, and the start time needs code for each system.

### D4: One thread of its own runs the store

`Setup` gets the field `drafts: Option<PathBuf>`, the data directory. `drive` starts one thread of the standard library, which opens the store one time and runs the requests of a queue in their order. Its answers come back as an `Input`, as the answers of the calls do. With no path, the core answers each ask with none and saves nothing.

The thread is not a task of `spawn_blocking`, because the end of a Tokio runtime waits for such a task. A blocked write would then hold the exit of the client longer than D8 allows. If the store did not open or the thread ended, each request gets a failed answer.

The thread keeps the last write of each draft that failed, a save or an end. It runs these writes again before the next write, and at the call `flush_drafts`. A newer write of the same draft replaces the failed one.

### D5: The interface of the core

| Call | What it does |
|---|---|
| `ask_draft(world, editor) -> DraftAsk` | Asks for the newest free draft. Gives the number of the ask |
| `take_drafts() -> Vec<FoundDraft>` | Gives each answer one time: the number of the ask, and the id and the text of the draft, or none |
| `save_draft(id, world, editor, text) -> Option<DraftId>` | Saves the text, and gives the id of the draft. An empty text ends the draft and gives none. A text over the limit saves nothing, and gives the id that the client named, or none |
| `flush_drafts()` | Runs each write that failed one more time. The client calls it at a quit |

`Snapshot` gets two counts: `drafts_found`, the answers that wait for the client, and `drafts_waiting`, the saves that did not end. `StatePart` gets `Drafts`, and a change names it when one of the two counts differs. `mark_all` marks it as each other part.

The core makes the id of a draft at the call, so the client has it before the write ends. The client names the draft by its id, so the core needs no table of the editors.

The core gives the warnings, so each client shows the same ones: `the drafts are not saved: <reason>` and `the text of the editor <name> is over 1 MiB, so its draft is not saved`. The core keeps one flag for the file and one for each draft over the limit. A write that changes the file clears its flag. The end of a draft that the file never held changes nothing, so it clears no flag. An ask for the draft of an editor clears the flag of its text, because a client asks for each new editor.

### D6: The state of an editor holds its draft

`EditorState` gets three things:

- The state of the draft: not asked, asked with the number of the ask, or known with the id or with none. It moves with the whole state in `swap` and `move_world`. So a rename brings no second ask, and an answer finds its editor by the number.
- The last save: its world, its editor name and its text. A draft that comes sets it to the world and the name of the ask and to the text of the draft.
- The entry of the history that shows, with the text before the walk.

After each message, the model asks for the draft of each editor of the layout on the screen for the current world that has the state "not asked". An editor behind another block of a stack counts too. When the answer comes, the draft goes into an empty editor with `set_text`. If the editor holds text, the draft goes first and that text below it. `Editors::give_to` holds this join inline today. It moves into one function of `EditorState`, `put_below`, and both places call it. If the editor shows an entry of the history that is not edited, the screen stays, and the draft stays saved. The model takes the answers after each message, as `take_pictures` does.

An editor with the state "asked" saves nothing, except at a quit. At a quit, its text becomes a new draft. The draft that was on its way is free after the end of the process.

### D7: What the draft text of an editor is

The draft text is the text of the editor. If the editor shows an entry of the history that is not edited, it is the text before the walk. `history_prev`, `history_next` and the choice of the history search set the entry through one new function, `set_entry`. The first entry keeps the text before it, and a next entry keeps that same text. The editor also keeps the text that the walk started with. If that text comes, the walk is over for this rule, also after an edit of an entry, so the draft is the text on the screen. A key and a paste make the edited entry the draft, and a next entry then keeps the edited text. Each new text that is no entry drops the whole walk: the clear after a send, a text that comes back, and a draft that comes. So the send of an entry ends the draft, and the next walk keeps the text of its own start.

The client decides this, and not the core, because a world has one walk and can have several editors. So a second editor of the world keeps its own draft.

### D8: When the client saves

An editor needs a save if its world, its name or its draft text differs from the last save of D6. So a rename and another id of the world need a save too, also with the same text, and also when the draft comes after the rename. Each function that can change the text marks the editor, and so do `swap` and `move_world`. After a message with a mark, the model starts one wait of 1 second, `Timer::Drafts`, if none runs. At its end, the client saves each marked editor that needs it. An editor whose draft text is empty and whose last saved text is not saves at once.

At a quit and at the end of the terminal input, `run` saves each editor that needs it, and calls `flush_drafts`. It then reads the changes of the core until `drafts_waiting` is 0, for at most 2 seconds. The driver of the core still runs in that time. No frame shows a warning that comes then, so `run` gives it to the program, and `mu client` writes it to stderr after the screen closed. A save that did not end gives a warning there too. The status stays 0. After an error of the terminal or a panic, no last save runs, and the save of the last second counts.

### D9: No span, one metric

A write to the file is an exit point. The core counts each request with the counter `mu.client.drafts` and the field `mu.draft.outcome`, `ok` or `error`. It gets no span, because a client can write each second. No field holds a text, a name or an id.

## Risks / Trade-offs

- [A write each second while the person types] → The write is one small row on a thread of its own. The loop of the screen never waits for it.
- [A take by a client that then crashes] → The draft is free again, because the lock is free.
- [A clock that goes back makes an older draft the newest] → Both drafts stay. The next client gets the other one.
- [`mu-model` links more crates] → D1. The build check and the size of the binary do not change, because the binary holds the crates already.
- [Each start makes a lock file] → The next open deletes the lock file of each ended client.

## Requirement map

| Requirement | Decision |
|---|---|
| An editor gets its draft back | D3, D6 |
| Each running client holds its own drafts | D3 |
| The client saves while the person types | D8 |
| A quit saves each draft | D4, D5, D8 |
| An empty editor has no draft | D5, D7, D8 |
| A step through the history changes no draft | D7 |
| Typed text goes below a draft that comes later | D6 |
| A draft follows its editor | D6, D8 |
| A draft with no editor stays | D2, D3 |
| A draft has at most 1 MiB | D5 |
| The client works with no file of the drafts | D4, D5 |
| The file of the drafts is private | D1, D2 |
| The core finds the draft of an editor for a client | D4, D5 |
| The core saves the drafts of a client | D4, D5 |
| A snapshot counts the saves that wait | D5 |
| Each other change names its parts | D5 |

## Reuse

- The store `crates/mu-drafts/src/lib.rs` (new) follows `crates/mu-remote/src/store.rs` and opens its file with `crates/mu-identity/src/private_file.rs`. It reads each column by its name.
- The lock `crates/mu-config/src/lock.rs` (new) is the file `crates/mu-core/src/lock.rs` (removed) with no change of its behavior.
- The drafts of the core `crates/mu-model/src/state/drafts.rs` (new) follow the pictures in `crates/mu-model/src/state/pictures.rs`: an ask, a count of the answers that wait, a part of a change, and a call that takes each answer one time.
- The thread and its answers `crates/mu-model/src/drafts.rs` (new) follow the replies in `crates/mu-model/src/calls.rs`.
- The rules of the terminal client `crates/mu-tui/src/drafts.rs` (new) use the waits of `crates/mu-tui/src/update.rs`. The join of two texts moves from `crates/mu-tui/src/model/editors.rs` to `crates/mu-tui/src/editor.rs`, and has one copy.
- The path of the file comes from `data_dir` in `crates/mu-cli/src/journal.rs`.
- The metric follows `crates/mu-model/src/telemetry.rs`.

## Invariants

- I1: At most one running client holds a draft. Enforced: `crates/mu-drafts/src/lib.rs`. Test: `two_stores_never_take_one_draft` in `crates/mu-drafts/tests/store.rs`.
- I2: A take, a put and an end change no draft that another running client holds. Enforced: `crates/mu-drafts/src/lib.rs`. Test: `a_held_draft_stays` in `crates/mu-drafts/tests/store.rs`.
- I3: The saves run in the order of the calls. Enforced: `crates/mu-model/src/drafts.rs`. Test: `the_last_text_wins` in `crates/mu-model/tests/drafts.rs`.
- I4: No text of an editor is lost when a draft comes. Enforced: `crates/mu-tui/src/drafts.rs`. Test: `typed_text_goes_below_the_draft` in `crates/mu-tui/tests/drafts.rs`.
- I5: The client never changes the bytes of a file that it cannot read. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `a_foreign_file_keeps_its_bytes` in `crates/mu-drafts/tests/store.rs`.
- I6: No metric and no log line holds the text of a draft. Enforced: `crates/mu-model/src/drafts.rs`. Test: none: the review reads the one metric and the two warnings.

## Not covered

- A crash in the moment between a send and the removal of its draft. The text was sent and also comes back. The removal starts with no wait, so the moment is some milliseconds.
- A crash after a send and before the answer of the server. The text is lost, as the owner accepted. #156 holds the keep of a sent text.
- Text typed with no current world. It goes to the first current world, and is saved from then on.
- With no `XDG_DATA_HOME` and no `HOME`, the client has no place for the file. It saves nothing and gives no warning.
- A file system with no working locks. SQLite needs them too, and the pairing file has the same limit.
- Two servers with a copy of one journal give one world the same id. A draft then shows for that world on both, because it is the same world.
- A rename of an editor in the arrange mode that the person does not save before a quit. The draft has the new name, and the layout has the old one. The draft stays saved, and #1019 reaches it.
- A file that does not open at the start and works later in the same run. The client saves drafts again after its next start.
- A step through the history in the moment before the draft comes. The draft stays saved and shows after the next start.
- A free draft of a world that gets another id, or of an editor that another client renames. It stays under the old id or name. #1019 reaches it.
- A text that the server refuses while the editor holds a newer text. The refused text comes back into the editor, and the next save writes it over the draft of the newer one. The newer text is in the history of the client until the client ends.
- A rename of an editor while its text is over the limit. The draft that the client saved before keeps the old name. #1019 reaches it.
- A read of a draft that fails while the file is open. The editor stays empty, and the warning says that the drafts are not saved. The draft stays in the file, and the next start tries it again.
- An older build does not open a file of a later format. The project supports no downgrade.
