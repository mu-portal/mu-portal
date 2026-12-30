# Design

## Context

See `proposal.md` for the reason and `explore.md` for the choices of the owner. These facts shape the design:

- `Keys` in `crates/mu-tui/src/model/keys.rs` holds an armed quit with a time or with none. The alert bar, the row of a small screen and the box of a catch-up each draw a hint of it.
- `dispatch_key` in `crates/mu-tui/src/update.rs` looks at the small screen first, then at a load, arrange mode, the completion menu, a key sequence, and a modal or the panes.
- Four key contexts exist. The names of their tables, their defaults, their checks and their lists in the API follow one pattern.
- `Keymap::get` gives a key with a modifier the entry of the plain key. `Keymap::get_exact` does not.
- `Core::unsaved_draft()` also gives a reason while a save still runs, because the end of the client waits for it. So it does not fit a box that opens in the middle of the work.
- The core finds a change of a part of the snapshot by a compare of its fields, in `crates/mu-model/src/state.rs`.

## Goals / Non-Goals

**Goals:**

- One state and one function for each way to a question: a key, a sequence, a wheel step and the command.
- The keys of the box come from `default-keys.toml` and the client layers only.

**Non-Goals:**

- No general confirm box for other actions. The box has one use, so it has no parameter for a title or an action.
- No change of what a quit saves, and no change of the line on stderr.

## Decisions

### D1: The confirm context is a fifth key context

`KeyContext::Confirm` binds its keys in the table `[keys.confirm]`. It follows the arrange context in each place: the table name, `KeyTables`, `context_of_table`, `check_keys`, `default-keys.toml`, the store, the service, the core and `mu config show`. The reply of the API gets `repeated Binding confirm_bindings = 23`.

| Key | Entry |
|---|---|
| `enter`, `space` | `modal-run` |
| `esc` | `modal-close` |

The entries `modal-run` and `modal-close` also run in the confirm context. `client-quit` runs in the four other contexts. Only `client-quit` uses the set `Contexts::ALL` today, so that set gets a name that says where a quit can start.

`check_keys` refuses each other entry with the text `<entry> does not run in the confirm box: keys.confirm binds modal-run and modal-close`. It refuses a wheel name in this context with a text of its own, because no other context refuses one.

An older client does not read the new list. An older server does not send it, and the client then has the default keys. A server of before this change says that a layer with `[keys.confirm]` is bad, as it does for each table that it does not know.

Alternative: the box uses `[keys.modal]`. Space types a character in the filter of the other modals, so the box needs a fixed key or the filter loses its space.

### D2: A confirm keymap needs both answers

`configure` in `crates/mu-tui/src/config.rs` refuses the bindings of the arrange context if no key leaves the mode. The same place refuses the ones of the confirm context if no key runs `modal-run`, or if none runs `modal-close`. The check becomes a function of the context that gives the warning or none. The warning is `keys.confirm binds no key to modal-run or no key to modal-close, so the box of a quit uses its default keys`.

### D3: The question is a state of its own

`Model` gets `asks_to_leave: bool`, which tells whether a quit waits for its answer. It is no kind of `Modal`, because it shows in three forms, stays over a resize and a catch-up, and has no selection. `leave_edits` and each other place that closes a modal do not touch it.

`QuitArm`, `HintForm`, `QUIT_WINDOW_MS` and their functions go, with each call of `disarm` and `disarm_key`. The tick for the end of the 2 seconds goes too.

### D4: One function opens the question

`ask_to_leave` in `crates/mu-tui/src/update.rs` ends a key sequence, closes the modal and sets the question. `save_before_quit` starts the saves of D6 and then takes a new snapshot of the core with `sync`. `quit_key` calls both functions. `quit_command` calls `save_before_quit`, and with the new snapshot it ends the client if nothing is lost, or it calls `ask_to_leave`. Without the new snapshot, a text whose save did not start before the command counts as saved.

`submit` empties the editor before it runs the entry of the command. So the line of the command is no text of an editor at that time.

### D5: The question takes each input first

`dispatch_key`, `on_paste` and `mouse_event` look at the question before anything else:

- A key: `get_exact` of the confirm keymap gives `modal-run`, `modal-close` or nothing. `modal-run` gives `Effect::Quit`. `modal-close` removes the question.
- A key that runs nothing, that no binding silences and that would type a character counts as dropped text while a catch-up runs, through `drop_text`. So a half line does not go to a world after the live point. The function `drop_typed` next to `drop_text` holds this test. The small screen and the load use it too, in place of their two copies.
- A paste calls `drop_text` as today, and does no more.
- A mouse event does nothing. `mouse_event` still ends an old press on a world tab, as it does behind a modal.

Neither `Keymap::get` nor the keymap of the panes has a part in the question. If a layer binds a key of `client-quit` to `modal-run`, the first press opens the question and the next one confirms it. The client does not refuse this, because a person writes it on purpose.

### D6: What the quit loses

| Loss | Source |
|---|---|
| Lines | `Snapshot::unsent`, as `waiting_lines` gives it |
| The text of an editor of a world | `Snapshot::unsaved_drafts` holds the id of its draft, or the text is over `DRAFT_MAX` |
| The text of an editor of no world | Always lost, because it has no draft |

`Snapshot::unsaved_drafts` is a new set of `DraftId`. `FailedWrites` in `crates/mu-model/src/drafts.rs` already keeps each failed write by the id of its draft, so its state gives the ids with the reason. A client with no file, or whose file did not open, adds the ids of `without_file`, because no save of it can work. One method of `Drafts` gives the set and the reason, and `Drafts::unsaved` calls it and adds the running save. The compare of `StatePart::Drafts` reads the set too.

`mu-tui` compares the set with the editors, because the client holds the live texts. So a failed save of the typed line `/client-quit`, or of an editor that is empty now, gives no false warning.

Alternative: one `bool` for all the drafts. It gives a false warning as soon as one save failed and another editor holds a saved text.

Before a question or a decision, the client calls `save_drafts` and `flush_drafts`. `save_drafts` gives the core the present text of each editor, and `flush_drafts` runs each failed write again. The client does not call `save_last_drafts`, because that function ends the wait for a pull that still runs.

The model keeps no copy of the losses. `losses` in `crates/mu-tui/src/model.rs` finds them for each drawing of the question and for the decision of the command, so the rows follow each change.

### D7: How the question shows

- On a big screen, `draw_question` in `crates/mu-tui/src/view.rs` draws the backdrop and a frame with `list_frame` and `padded`, in the center. The rows are the lines, the drafts and the keys. The box is as wide as its longest row and title, and at most as wide as the screen less 2 columns of frame and 2 of padding. `wrap` splits a longer row. It sets no cursor, so the cursor hides.
- On a small screen, `draw_too_small` shows the short text in place of the size.
- During a catch-up, `draw_load` shows the short text in place of `disconnected`.

One function gives the short text for both. `first_key` in `crates/mu-tui/src/arrange.rs` gives the first key of an entry today. It moves to `crates/mu-tui/src/keymap.rs` and gets a sibling that gives all the names in the order of the keymap. The row of the keys takes the first two names of `modal-run`. `leader_text` in `crates/mu-tui/src/entry_view.rs` uses `first_key` in place of its own copy.

The rows of the losses are in the style `notice-warning`, and the row of the keys is in the style `modal`. So the color marks what is lost, and the words say it too.

### D8: The description of the entry

The registry text of `client-quit` becomes `leave the client; it asks first if a key runs it or a text is lost`. The help, the list of commands and the hint of the editor take it from there.

### D9: No new span and no new metric

The change adds no entry point, no exit point and no seam. The counter of the drafts counts the saves that the question starts, as it counts each other step of the file.

### D10: The picture of the start page

The tape `docs/pictures/tapes/stay-connected.tape` presses Ctrl+C, takes the still, and then presses Enter. The still keeps the name `quit-hint.png`, so no list and no link changes. `mise run docs:pictures` makes the files again.

## Risks / Trade-offs

- [After a slip on Ctrl+D, a person types on without a look, and the first space ends the client] → The owner chose the keys. The drafts survive the quit. The lines that wait are lost, and the box names them. A person can bind `space` to `none`.
- [A person who knows the two presses stays in the client] → The box names its keys.
- [A save can fail for the first time after `/client-quit`] → The client does not know it at the decision, so it ends. The line on stderr says that the drafts are not saved, as today. A wait for the save would make each quit slower.
- [Many tests name the two presses] → Each one changes to the box or goes. The tasks name the files.

## Requirement map

| Requirement | Decision |
|---|---|
| A key of client-quit opens the confirm box | D3, D4 |
| Only the keys of the confirm context answer the box | D1, D5 |
| Only an answer closes the confirm box | D3, D5 |
| The confirm box names the lines that the quit drops | D6, D7 |
| The confirm box tells that unsaved drafts are lost | D6, D7 |
| The confirm box starts a save of the drafts | D4, D6 |
| The confirm box names its keys | D7 |
| A small screen asks in its first row | D7 |
| The box of a catch-up asks in its last part | D7 |
| A key of client-quit can also confirm | D5 |
| The client restores the terminal | D5 |
| The client turns on the kitty keyboard protocol | D5 |
| A notice says that a catch-up dropped text | D5 |
| A catch-up takes only a quit and its answer | D5 |
| No input of a catch-up acts after it | D3, D5 |
| A catch-up goes on after a lost stream | D7 |
| The command client-quit leaves if nothing is lost | D4, D6 |
| A small screen takes only a quit and its answer | D5 |
| The client needs a screen of 40 columns and 8 rows | D7 |
| The default keys of the modal context | D4 |
| The default keys of the completion context | D4 |
| The table keys.confirm binds the keys of the confirm box | D1 |
| A bad binding of a confirm key makes its layer bad | D1 |
| A confirm keymap with no answer is refused | D2 |
| A bad binding of a modal key makes its layer bad | D1 |
| The keys table holds the panes context | D1 |
| A bad key sequence makes its layer bad | D1 |
| A snapshot names the drafts that are not saved | D6 |
| The default keys of arrange mode | D3, D4 |
| Esc keeps the editor | D4 |
| A key that is not a next key ends the sequence | D4 |
| A whole name shows its argument and description | D8 |

## Reuse

- The key context follows `KeyContext::Arrange` in `crates/mu-config/src/entries.rs`, `crates/mu-config/src/layer.rs`, `crates/mu-config/src/default-keys.toml`, `crates/mu-proto/proto/mu/v1/portal.proto`, `crates/mu-server/src/store.rs`, `crates/mu-server/src/service.rs`, `crates/mu-model/src/configure.rs` and `crates/mu-cli/src/config_verb.rs`.
- The refusal of a keymap follows `leaves` and `no_leave_key` in `crates/mu-tui/src/config.rs`.
- The names of the keys come from `first_key`, which moves from `crates/mu-tui/src/arrange.rs` to `crates/mu-tui/src/keymap.rs`.
- The test for dropped typed text of `crates/mu-tui/src/update.rs` becomes one function for its three places.
- The exact keys come from `Keymap::get_exact` in `crates/mu-tui/src/keymap.rs`, as the completion menu reads them.
- The question is in `crates/mu-tui/src/question.rs` (new), with its rows and its short text as functions of plain values. The armed quit leaves `crates/mu-tui/src/model/keys.rs`.
- The frame, the padding and the split of a row come from `crates/mu-tui/src/view.rs`.
- The saves come from `save_drafts` in `crates/mu-tui/src/drafts.rs` and `flush_drafts` in `crates/mu-model/src/core.rs`.
- The new field of the snapshot stands next to `drafts_waiting` in `crates/mu-model/src/edge.rs`.
- The table of the keys in the guide comes from `docs/keys/tables.mjs`.

## Invariants

- I1: While a question is open, only a key of the confirm context ends the client or closes the question. Enforced: `crates/mu-tui/src/update.rs`. Test: `no_other_input_answers_the_question` in `crates/mu-tui/tests/question.rs`.
- I2: No press of a key of `client-quit` ends the client, unless the confirm context binds that key to `modal-run`. Enforced: `crates/mu-tui/src/update.rs`. Test: `no_press_of_a_quit_key_ends_the_client` in `crates/mu-tui/tests/question.rs`.
- I3: A question changes the text of no editor. Enforced: `crates/mu-tui/src/update.rs`. Test: `no_other_input_answers_the_question` in `crates/mu-tui/tests/question.rs`.
- I4: Each keymap of the confirm context has a key for each of the two answers. Enforced: `crates/mu-tui/src/config.rs`. Test: `a_confirm_keymap_with_no_answer_is_refused` in `crates/mu-tui/tests/question.rs`.

Review alone enforces the text of the pages and the picture of the start page.

## Not covered

- A first save that fails after the client decided to end. The line on stderr covers it, as the part Risks says.
- An editor whose stored draft did not come yet. The client saves its text at the end and not when the box opens, so the box does not name a failure of that save.
- A person who holds Enter on `/client-quit`. The terminal repeats the key, and the repeat can confirm the box that the command opened. The terminals that do not mark a repeat give no way to know it.
- A mouse button that the person holds while the box opens and releases while it is open. The help has the same case today. A border that moved before stays on the screen, and the client saves it with the next drag of a border.
- A terminal that does not report a modifier. It sends Shift+Enter as Enter, so that key confirms there.
- The help lists the keys of `modal-run` and `modal-close` of the modal context only. The box itself names the keys of the confirm context.
