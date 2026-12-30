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
| `remove(id) -> Result<(), TakeError>` | Checks the holder of `id`, and deletes the row |

`TakeError` is `InUse`, `Gone` or `Failed(DraftsError)`. `leave` is the id of the draft that the editor held, or none for an empty editor. If this client does not hold `leave`, the pull fails and changes nothing.

The new time is `now_ms`, or one more than the newest time of that world and editor if that is later. So the next start gives the pulled draft, also after a clock that went back.

Alternative: `pull` also writes the old text. The save of the old text goes through the same queue just before, so its row is there. One path writes a text.

`list` reads whole texts. A read of 1000 drafts of 10,000 bytes took 18 ms, and it runs on the thread of the file.

### D2: Three steps and one queue of answers in the core

`DraftStep` gets `List`, `Pull` and `Remove`. The core gets these calls, and each one gives a `DraftAsk`:

| Call | What it does |
|---|---|
| `list_drafts()` | Asks for the list |
| `pull_draft(id, world, editor, leave)` | Asks for the pull |
| `delete_draft(id)` | Asks for the delete |

`take_drafts()` gives `Vec<DraftReply>` in place of `Vec<FoundDraft>`. `DraftReply` is `Found`, `Listed`, `Pulled` or `Deleted`, and each one has its ask. One queue keeps the order: an editor has its own draft before the first list comes. `drafts_found` of the snapshot counts the replies.

The core maps the world of each listed draft with `Session::moved`, so a draft of an old id names the world of now.

Before a pull, the thread runs each failed write again. If the write of `id` or of `leave` still fails, the pull fails with that reason. After a pull or a delete that works, the thread drops each failed write of the pulled or the deleted draft. A pull and a delete that fail do not run again. `pull_draft` refuses at once if the text of the target editor is over the limit, because the core knows these editors.

The core gives the warnings: `another client uses this draft`, `this draft is gone`, `the draft did not move: <reason>`, `the draft is not deleted: <reason>` and `the drafts did not load: <reason>`. With no file, `list_drafts` answers with a failure.

### D3: One rule for the warnings of the file

A failed step says whether the file is open. This gives three cases:

- The file did not open. The first failed step gives the warning `the drafts are not saved: <reason>`, and no other one comes in this run.
- A write failed. The flag and the warning work as today: the warning comes one time, and a write that changes the file with no failed write left clears both.
- The read of a draft for an editor failed, and the file is open. A flag of its own gives `a stored draft did not load: <reason>` one time. A read that works clears the flag. The warning ends with its own time, and no save removes it.

### D4: The core says which text is not saved

`Core::unsaved_draft() -> Option<String>` gives the reason of the last write answer if it was a failure. Otherwise it gives the warning of one editor whose text is over the limit, the first one by its world and name. `save_last` in `run` saves, flushes, waits, and then returns this value or the text for a save that did not end. It no longer compares the ids of the alerts.

An answer to a write is a failure exactly if a failed write is left, because each write runs all of them. For a file that did not open, the thread keeps the ids of the drafts that a save named, and an end removes its id. The answer is a failure if an id is left. So a quit with nothing to save gives no line.

### D5: The argument of draft-list

`ArgKind` gets `WorldOrAll`: the name of a world, or `*`. The core checks a name as it checks `World`, so a bad name keeps the text of the editor. `*` and no argument pass. The values for the completion are the names of the worlds and then `*`. The client checks the name again when the entry runs, because a key can name a world that left.

The entries are `draft-list`, `draft-next-world` and `draft-delete` in the group `Editor`, with the noun `draft`. The last two exist only in the modal context, and `default-keys.toml` binds Ctrl+W and Ctrl+X to them.

The entries that act only in one modal are a constant for the search view today. It becomes a function that gives the modal kind of an entry. A key whose entry belongs to another modal counts as a key with no binding, as it does today for the search view.

### D6: The list is a fifth content of the modal

`DraftList` in `crates/mu-tui/src/draft_list.rs` holds the drafts of the last answer, the scope, the search text, the rows, the selection, the anchor and one state: `Loading`, `Ready`, `Asks(DraftId)` or `Waits`. It has no access to the core, so a unit of it is a plain value.

The scope is `World(WorldId)` or `All`. `draft-next-world` finds the next scope in a list that it makes from the present worlds and the drafts.

The model gives it the names of the worlds and the time at each frame, so the ages and a new name of a world are right while it is open. The age has whole minutes, hours or days, rounded down. The columns of the editor and of the world take at most a quarter of the row each.

The parts that the history search has already move, and both use them:

- `cut` and the spans of a text with `⏎` and `…` go into `crates/mu-tui/src/text_row.rs`.
- `draw_history` becomes `draw_list_at_editor`, which takes the title, the rows, the empty text, the search text and an optional note at the right end of the search row.
- `search_area` takes the count of the rows and the anchor.

The count for the height is the count of the drafts of the scope, so the search text does not change the height.

While a row asks, it shows `Enter deletes this: ` before its text, and the search row shows `any other key keeps the draft`.

### D7: How the client pulls

At Enter, the model saves each editor that needs it, sends `pull_draft` with the id of the target editor as `leave`, and keeps the ask, the key and the text of that editor. The reply finds the editor by the ask, as the reply to an ask for a draft does. So a rename or another id of the world in between does not lose it.

When the pull worked, the model does this:

1. If another editor of this client holds the id, it takes the live text of that editor and empties the editor. Otherwise it takes the text of the reply.
2. It puts the text in the target. If the text of the target changed since Enter, that text goes below, with `put_below`.
3. It ends the walk through the history of the world of each editor that it changed, with the new call `Core::end_walk`. Otherwise Down puts the old text over the pulled one.
4. It gives the target the id, and no last save, so the next save writes the row with the present text, world and name.
5. The emptied editor has no id and keeps its last save. So the next check saves an empty text, which clears the flag of a text over the limit and changes no row.

It closes the list if it is still open. Esc during the pull closes the list, and the pull still ends as above.

If the pull failed, the model asks for the list again. The list stays open and shows the old rows until the reply.

### D8: How the client deletes

`draft-delete` on a free draft or on a draft of this client sets the state `Asks`. On a draft in use, it gives the warning and asks nothing. Each action of the modal goes through one function that ends `Asks` first, except `modal-run`, `draft-delete` and `modal-close`.

When the delete worked, the model looks for an editor with that id. If its draft text is the text of its last save, it empties the editor and ends the walk of its world. If not, it keeps the text and takes the id away, so the next save makes a new draft. Then it asks for the list again. The selection stays on the same row number, or on the last row.

### D9: No new span and no new metric

The counter `mu.client.drafts` counts each step of the file, so it counts the three new steps. `InUse` and `Gone` count as `ok`, because the file worked. No field holds a text, a name or an id.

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
| The core names a text that is not saved | D4 |

## Reuse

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
- I6: No metric and no log line holds the text of a draft. Enforced: `crates/mu-model/src/drafts.rs`. Test: none: the review reads the counter and the warnings.

## Not covered

- A text that was never saved, because it is over the limit or the file takes no write. It has no row in the file, so the list does not show it. It is still in its editor.
- A text typed with no current world. It is no draft until a world is current.
- A draft that another client adds, changes or deletes while the list is open. The list shows it after the next load.
- The place of the cursor and the undo steps of a pulled text. The cursor is at the end, and the undo starts new.
- A crash between the pull in the file and the frame that shows it. The draft has the new editor, and the next start gives it to that editor.
- A crash after the pull of a draft of another editor whose newer text was not saved yet. The last second of that text can be lost, as for each text.
- A thread of the file that did not start. Each save fails, and a quit writes a line also with nothing to save.
- A world with the name `*`. The commands of a client cannot name it in this list.
- Many thousands of drafts, or drafts of many megabytes together. The list reads them all.
