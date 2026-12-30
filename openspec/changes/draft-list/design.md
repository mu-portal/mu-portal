# Design

## Context

See `proposal.md` for the reason and `explore.md` for the choices of the owner. These facts shape the design:

- The file has one row for each draft, with its holder. `DraftStore` finds a draft only by its world and editor. One thread of the core runs the steps of the file in the order of the calls, and it keeps each failed write to run it again.
- `mu-tui` holds the live text of each editor in `EditorState`, with the id of its draft and the last save. An editor that the layout does not show keeps its state.
- The history search is a modal next to the editor. It draws its rows, its search row and its place with functions of its own.
- One key table serves each modal but the completion menu. An entry of the search view does nothing in the other ones.
- A text that the server refuses replaces the text of its editor, also while a modal is open.

## Goals / Non-Goals

**Goals:**

- One way for the terminal client and the later Mac app: the core lists, pulls and deletes, and gives the warnings.
- No change of the format 1 of the file.

**Non-Goals:**

- No general list widget. The list and the history search share the functions that both need, and no trait.
- No follow of the changes that another client makes while the list is open. Each action checks the draft again.

## Decisions

### D1: The store gets three functions

| Function | What it does, in one exclusive transaction |
|---|---|
| `list() -> Vec<ListedDraft>` | Reads each draft, the newest first, then the higher id first. The holder is `Nobody`, `ThisClient` or `Another`, by the lock files |
| `pull(id, world, editor, leave, now_ms) -> Result<Draft, TakeError>` | Checks the holder of `id`. Sets the holder of `leave` to null. Gives `id` the world, the editor, the own holder and a new time |
| `remove(id, shown) -> Result<(), TakeError>` | Checks the holder of `id`. If no client holds it, compares its text with `shown`, the text that the list showed. Deletes the row |

One function on the lock files, `Locks::holder`, tells `Nobody`, `ThisClient` or `Another` from the holder of a row. `take` uses it too, in place of its own check.

`TakeError` is `InUse`, `Gone`, `Changed` or `Failed(DraftsError)`. Only `remove` gives `Changed`: another client can take a free draft, change it and end while the list is open. A draft that this client holds has no compare, because a failed save of it runs again just before the delete. `leave` is the id of the draft that the editor held, or none for an empty editor. If this client does not hold `leave`, the pull fails and changes nothing.

The new time is `now_ms`, or one more than the newest time of that world and editor if that is later. `put` never lowers the time of a row that exists. So the next start gives the pulled draft, also after a later save and after a clock that went back.

Alternative: `pull` also writes the old text. The save of the old text goes through the same queue just before, so its row is there. One path writes a text.

`list` reads whole texts. A read of 1000 drafts of 10,000 bytes took 18 ms, and it runs on the thread of the file.

### D2: Three steps and one queue of answers in the core

`DraftStep` gets `List`, `Pull` and `Remove`. The core gets these calls, and each one gives a `DraftAsk`:

| Call | What it does |
|---|---|
| `list_drafts()` | Asks for the list |
| `pull_draft(id, world, editor, leave)` | Asks for the pull |
| `delete_draft(id, shown)` | Asks for the delete of the draft that the list showed with the text `shown` |

`take_drafts()` gives `Vec<DraftReply>` in place of `Vec<FoundDraft>`. `DraftReply` is `Found`, `Listed`, `Pulled` or `Deleted`, and each one has its ask. One queue keeps the order: an editor has its own draft before the first list comes. `drafts_found` of the snapshot counts the replies.

The core maps the world of each listed draft with `Session::moved`, so a draft of an old id names the world of now.

Before a pull, the thread runs each failed write again. If the write of `id` or of `leave` still fails, the pull fails with that reason. After a pull or a delete that works, the thread drops each failed write of the pulled or the deleted draft. A pull and a delete that fail do not run again. Their answers also say whether a write changed the file and whether a failed one is left, as the answer to a write does. The core applies D3 and D4 to each of these answers.

The core gives the warnings: `another client uses this draft`, `this draft is gone`, `another client changed this draft`, `the draft did not move: <reason>`, `the draft is not deleted: <reason>` and `the drafts did not load: <reason>`. With no file, `list_drafts` answers with a failure.

### D3: One rule for the warnings of the file

A failed step says whether the file is open. This gives three cases:

- The file did not open. The first failed step gives the warning `the drafts are not saved: <reason>`, and no other one comes in this run.
- A write failed. The flag and the warning work as today: the warning comes one time, and a write that changes the file with no failed write left clears both.
- The read of a draft for an editor failed, and the file is open. A flag of its own gives `a stored draft did not load: <reason>` one time. A read that works clears the flag. The warning ends with its own time, and no save removes it.

### D4: The core says which text is not saved

`Core::unsaved_draft() -> Option<String>` gives the reason of the last answer that left a failed write, and none after an answer that left none. While a save or the end of a draft still runs, it gives `the last save did not end`, if there is no other reason. A client that got no place for the file has a reason of its own while it holds a text, and it warns one time, at the first text that it cannot save. A text over the limit is not in it. The client holds the live texts, so it looks for one that is over `DRAFT_MAX` itself. The set of the core has only the places that got a warning, and a place stays there after a rename. The text of the warning is a public function of the core, `draft_too_large(editor)`, so it has one copy.

`save_last` in `run` saves, flushes and waits. Then it returns `unsaved_draft()`, or the warning for the first editor with a text over the limit. It no longer compares the ids of the alerts.

An answer to a write is a failure exactly if a failed write is left, because each write runs all of them. `Writer::failed` holds these writes also for a file that did not open: a save replaces the entry of its draft, and an end only removes it. So a quit with nothing to save gives no line.

### D5: The argument of draft-list

`ArgKind` gets `WorldOrAll`: the name of a world, or `*`. The core checks a name as it checks `World`, so a bad name keeps the text of the editor. `*` and no argument pass. The values for the completion are the names of the worlds and then `*`. A key can name a world that left, so the client asks the core for the world of the name when the entry runs. The new call `Core::world_named(name)` gives its id, or gives the warning of `unknown_world` in `crates/mu-model/src/texts.rs`. The client has no text of its own for it.

The entries are `draft-list`, `draft-next-world` and `draft-delete` in the group `Editor`, with the noun `draft`. The last two exist only in the modal context, and `default-keys.toml` binds Ctrl+W and Ctrl+X to them.

The entries that act only in one modal are a constant for the search view today. It becomes a function that gives the modal kind of an entry. A key of `history-search` whose modal entry belongs to another modal still moves the selection up, as it does today for the entries of the search view. Each other key of such an entry does nothing.

### D6: The list is a fifth content of the modal

`DraftList` in `crates/mu-tui/src/draft_list.rs` holds the drafts of the last answer, the scope, the search text, the rows, the selection, the anchor and one state: `Loading`, `Ready`, `Asks(DraftId)` or `Waits`. It has no access to the core, so a test makes one from plain values.

Before each `list_drafts`, the model saves each editor that needs it. So the end of the draft of a typed `/draft-list` and the last text of each other editor are in the queue before the list.

The scope is `World(WorldId)` or `All`. `draft-next-world` finds the next scope in a list that it makes from the present worlds and the drafts.

The model gives it the names of the worlds and the time at each frame, so the ages and a new name of a world are right while it is open. The age has whole minutes, hours or days, rounded down. The column of the editor takes at most a quarter of the row. The column of the world takes at most a quarter too, or more while the text keeps a quarter. So the name of an unknown world is whole on a screen of 80 columns.

The parts that the history search has already move, and both use them:

- One function, `open_at_editor`, opens a modal next to the editor and says whether it had room. The history search, the search view and the list call it. Only the list warns if there is no room.

- `cut` and the spans of a text with `⏎` and `…` go into `crates/mu-tui/src/text_row.rs`.
- `draw_history` becomes `draw_list_at_editor`, which takes the title, the rows, the empty text, the search text and an optional note at the right end of the search row.
- `search_area` takes the count of the rows and the anchor.

The count for the height is the count of the drafts of the scope, so the search text does not change the height.

While a row asks, it shows `Enter deletes this: ` before its text, and the search row shows `any other key keeps the draft` in place of the count of the other worlds.

### D7: How the client pulls

At Enter, the model saves each editor that needs it, sends `pull_draft` with the id of the target editor as `leave`, and keeps the ask, the key and the text of that editor. The reply finds the editor by the ask, as the reply to an ask for a draft does. So a rename or another id of the world in between does not lose it.

When the pull worked, the model does this:

1. If another editor of this client holds the id, it takes the draft text of that editor and empties the editor. The draft text is the live text, or the text before the walk if the editor shows an entry of the history with no edit. Otherwise it takes the text of the reply.
2. It puts the text in the target. If the text of the target changed since Enter, that text goes below, with `put_below`.
3. It ends the walk through the history of the world of each editor that it changed, with the new call `Core::end_walk`. Otherwise Down puts the old text over the pulled one. The text that the walk kept goes into the history, as at a send, unless it is still a draft. So Up gives it back, also in another editor of that world. The core names this change of the history, so an open history search shows the text at once.
4. It gives the target the id, and no last save, so the next save writes the row with the present text, world and name.
5. The emptied editor has no id and keeps its last save. So the next check saves an empty text, which changes no row.

A new editor can still wait for its draft at Enter, and the file can give it the draft of the pull or the delete. So with such an editor the model starts neither. It loads the list again, and the person presses the key again.

Before the pull, the model checks that the text of the target is not over `DRAFT_MAX`. If it is, the model gives the warning of `draft_too_large` and sends no pull.

From Enter to the reply, the model saves neither the target nor the editor that holds the pulled draft. A save under the old id fails after the pull, because the row is free then. At a quit in this time, a text of one of them that changed since Enter is saved as a new draft.

It closes the list if it is still open. Esc during the pull closes the list, and the pull still ends as above.

If the pull failed, the model asks for the list again. The list stays open and shows the old rows until the reply.

### D8: How the client deletes

`draft-delete` on a free draft or on a draft of this client sets the state `Asks`. On a draft in use, it gives the warning and asks nothing. `DraftList` itself holds the rule: each of its functions that changes the selection, the scope or the search text ends `Asks` first. So a character, a paste and the wheel end it too. Only `modal-run` in the state `Asks` gives the id to delete.

While a delete runs, the state is `Waits`, as in a pull. The list then takes only `modal-close` and the quit, so a held Enter gives one step.

When the delete worked, the model looks for an editor with that id. If its draft text is the text that the list showed for that id, it empties the editor and ends the walk of its world, as step 3 of D7 does. If not, it keeps the text, and takes away the id and the last save, so the next save makes a new draft. The last save is no measure here, because a text that came back is saved while the list is open. Then it asks for the list again. The selection stays on the same row number, or on the last row.

### D9: No new span and no new metric

The counter `mu.client.drafts` counts each step of the file, so it counts the three new steps. `InUse`, `Gone` and `Changed` count as `ok`, because the file worked. No field holds a text, a name or an id.

## Risks / Trade-offs

- [A second client can take the freed old text before the person pulls it back] → It then shows `in use` in the list. No text is lost.
- [Ctrl+W deletes a word in many programs] → In the list it changes only the view. The key is configurable.
- [The list is old while another client works] → Each action checks the draft in the transaction, and a refusal loads the list again.
- [The move of the row functions can change the history search] → Its tests stay as they are and have to pass.

## Requirement map

| Requirement | Decision |
|---|---|
| The entry draft-list opens the list | D5, D6 |
| Each row tells a draft from the others | D1, D6 |
| The list steps through the worlds | D5, D6 |
| The search row tells about other drafts and about a delete | D6, D8 |
| Typed text narrows the drafts | D6 |
| Enter pulls the draft into the editor | D1, D2, D7 |
| A draft of another editor of the client moves | D7 |
| The client refuses a pull that cannot work | D1, D2, D7 |
| A delete asks first | D5, D8 |
| A delete empties the other editor | D2, D8 |
| The list follows the client | D2, D6 |
| A draft that does not load has its own warning | D3 |
| A quit saves each draft | D4 |
| An empty editor has no draft | D7 |
| The client works with no file of the drafts | D3 |
| The core lists the drafts for a client | D1, D2 |
| The core pulls a draft for a client | D1, D2 |
| The core deletes a draft for a client | D1, D2 |
| The core names a write that is left | D4 |
| A modal draws over the panes and moves none | D6 |
| The content of a modal gives its size | D6 |
| A modal scrolls its lines | D6 |
| The keys move the selection | D5 |
| The key that opens the search moves up in it | D5 |

## Reuse

- The check of a holder moves from `newest_free` into `Locks`, and has one copy.
- The functions of the store follow `take` in `crates/mu-drafts/src/lib.rs`: one exclusive transaction, the lock files, and each column by its name.
- The steps and the replies follow `crates/mu-model/src/drafts.rs` and `crates/mu-model/src/state/drafts.rs`.
- The list `crates/mu-tui/src/draft_list.rs` (new) follows `crates/mu-tui/src/history_search.rs`, and ranks with `rank_words` of `crates/mu-model/src/rank.rs`.
- The row of a text `crates/mu-tui/src/text_row.rs` (new) holds functions that move from `crates/mu-tui/src/history_search.rs`.
- The modal and its place are in `crates/mu-tui/src/modal.rs`, and the frame, the rows and the search row are in `crates/mu-tui/src/view.rs`.
- The pull uses `set_text` and `put_below` of `crates/mu-tui/src/editor.rs`.
- The entries follow `search-open` and `search-kind-next` in `crates/mu-config/src/entries.rs` and `crates/mu-tui/src/registry.rs`.
- The argument follows `WorldOrPlace` in `crates/mu-model/src/commands.rs`.

## Invariants

- I1: A pull and a delete change no draft that another running client holds. Enforced: `crates/mu-drafts/src/lib.rs`. Test: `a_pull_and_a_remove_leave_a_held_draft` in `crates/mu-drafts/tests/store.rs`.
- I2: Of two clients that pull one draft at one time, exactly one gets it. Enforced: `crates/mu-drafts/src/lib.rs`. Test: `two_stores_never_pull_one_draft` in `crates/mu-drafts/tests/store.rs`.
- I3: After a pull, the text that the target editor held is a draft in the file or is in the editor. Enforced: `crates/mu-tui/src/drafts.rs`. Test: `a_pull_keeps_the_old_text` in `crates/mu-tui/tests/draft_list.rs`.
- I4: A pull that fails changes no row and no editor. Enforced: `crates/mu-drafts/src/lib.rs`. Test: `a_pull_that_fails_changes_nothing` in `crates/mu-drafts/tests/store.rs`.
- I5: Only `modal-run` deletes a draft. Enforced: `crates/mu-tui/src/update.rs`. Test: `no_other_key_deletes` in `crates/mu-tui/tests/draft_list.rs`.
- I6: No metric and no log line holds the text of a draft. Enforced: `crates/mu-model/src/drafts.rs`. Test: `each_step_of_the_file_counts` in `crates/mu-model/tests/drafts.rs`.
- I7: No order of saves, pulls, deletes and ends of two clients loses or changes a text, except the text that a delete or an end names. Enforced: `crates/mu-drafts/src/lib.rs`. Test: `no_step_loses_another_text` in `crates/mu-drafts/tests/store.rs`.

## Not covered

- A text that was never saved, because it is over the limit or the file takes no write. It has no row in the file, so the list does not show it. It is still in its editor.
- A text typed with no current world. It is no draft until a world is current.
- A draft that another client adds, changes or deletes while the list is open. The list shows it after the next load. A pull gives the new text, and a delete refuses it.
- The place of the cursor and the undo steps of a pulled text. The cursor is at the end, and the undo starts new.
- A crash between the pull in the file and the frame that shows it. The draft has the new editor, and the next start gives it to that editor.
- A crash after the pull of a draft of another editor whose newer text was not saved yet. The last second of that text can be lost, as for each text.
- A quit before the answer to a pull whose target editor got another name, or whose world got another id, after the pull started. The draft stays under the old name or the old id. No text is lost, and the list shows it.
- A text that is sent or cleared in the target editor while a pull runs, with a new text typed before the pull is refused. The new text keeps the id of the old draft. After a quit before the refusal, the old text stays in the file as a free draft. No text is lost.
- A thread of the file that did not start. Each save fails, and a quit writes a line also with nothing to save.
- A pull or a delete that fails or does not end while the client quits. The draft stays in the file, no text is lost, and the quit writes no line about it.
- A row of the file with an id or a name that this build does not write. The list does not load, and the warning names the draft.
- A world with the name `*`. The commands of a client cannot name it in this list.
- Many thousands of drafts, or drafts of many megabytes together. The list reads them all.
