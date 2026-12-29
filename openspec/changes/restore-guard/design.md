# Design

## Context

See `proposal.md` for the reason. `explore.md` holds the choices C1 to C7 and the tests of the assumptions A1 to A4.

- `restore_journal` in `crates/mu-server/src/service.rs` runs `restore` of `crates/mu-server/src/backup.rs`. This reads the header, starts the restore of the journal, sends it each event, and calls `finish`. `finish` checks the new file and swaps it with the journal file.
- After the swap, a task of its own reads the ids again with `Portal::refresh_ids`, lets the presence follow the journal, and starts another task that calls `Portal::release`. A caller that goes away stops none of these steps.
- `FileJournal` refuses a restore if it holds events. It has a flag for a restore that runs, and it clears the flag at the end of `finish`. So nothing covers the time from the swap to the release. If the backup holds no event, the events check does not help either.
- `Portal::held` is one bool: the server waits, or it does not. Each session reads it before a connect and before it records a note.
- `WorldIds::refresh` asks the journal for the id of each world. If the journal gives an error, the refresh logs it and keeps the old id. Only a world that the backup does not hold needs a write (A1).
- A report of a device takes the names of the list, turns each id into a name, and turns the name into an id again under the lock of the presence. Between the swap and the refresh, the list holds the old ids. A report with the new id then finds no name, and the server drops the position. The client does not send it again before the position rises.

## Goals / Non-Goals

**Goals:**

- One value that says who may restore now, with no gap from the header to the release.
- No released world with an id that the journal does not hold.
- No lost value of a report.

**Non-Goals:**

- A restore into a server that connects its worlds.
- A lock between a restore and a reload, an add or a removal of a world. The lock `adding` of `WorldIds` and the refresh cover these today.

## Decisions

### D1: The hold has three states

A new file `crates/mu-core/src/hold.rs` holds the type `Hold` with the states `Released`, `Waiting` and `Restoring`. `Portal` and each session share it in the place of the bool.

- `Portal::is_held` is true for `Waiting` and `Restoring`, so each check of a session stays as it is.
- `Portal::take_restore` moves `Waiting` to `Restoring` and gives a `RestoreTurn`. From `Restoring` it gives the error that a restore runs, and from `Released` the error that the server does not wait.
- The drop of a `RestoreTurn` moves `Restoring` back to `Waiting`. In another state it does nothing.
- `Portal::release` takes the `RestoreTurn`, so only the restore that runs can release the worlds. It moves the state to `Released` at its call, and gives a future that connects the worlds. So a restore after the answer of the first one never finds `Restoring`.

One value with one lock makes each of these moves one step. Two bools need an order of the reads, and a reader between two writes sees a state that does not exist.

### D2: The turn starts after the checks of the journal

`restore` of `backup.rs` gets the portal. It calls `Journal::restore` with the header first, as today, and then takes the turn. So a bad header, a journal in memory and a journal with events keep their errors, and they come first.

There is no gap. `FileJournal` sets its own flag in `Journal::restore` and keeps it until `finish` ends, so a second call gets `RestoreError::Busy` from the journal until then. The turn starts while this flag is set, and it lasts until the release. If the server refuses the turn, the restore of the journal drops, which removes the new file and clears the flag.

The turn goes with the restore into the task after the swap, and then into the task of the release. If a client leaves during the upload, the call drops, and the turn with it. The server then waits again.

The alternative is the turn before `Journal::restore`. A server with events would then say that it does not wait, and the person would restart it for nothing.

### D3: The codes and the texts

- The server does not wait: `failed_precondition`, `the server does not wait for a restore: start it with mu server --wait-for-restore`. `crates/mu-server/src/backup.rs` holds the text, because the core knows no verb.
- A restore runs: `aborted`, the text of `RestoreError::Busy`, also for a refused turn.
- An id that the journal cannot store: `internal`, `the restored journal is in place, but it cannot store the id of <names>: <cause>. Remove the cause, and then start the server again with mu server restart`. It names the verb, because a start with the flag refuses a journal with events. The names are in their order. `mu_config::listed` joins them, and `JournalError::cause` gives the cause of the first one.

`mu journal restore` prints the message of the server after the name of the file, as today.

### D4: A failed id keeps the worlds

`WorldIds::refresh` gives the changed names and the names that failed, each with its error. `Portal::refresh_ids` tells the session of each changed world and counts the change of the list, as today, and gives both lists. If a name failed, `restore_journal` lets the presence follow the journal, does not release, and gives the error of D3. The task also writes the error to the log, because the client can be gone. The turn drops, so the server waits again. With events in the journal, a later restore gets the error of the events check. A connect gets `WaitsForRestore`.

A server that waits connected no world, so its record of a restart would turn each `autoconnect` off. Today the new server ignores the record only if it waits too. After a failed id with events in the journal, it does not wait. So `serve` gives an empty record while the server waits, and each world then follows its `autoconnect`.

At the next start, the server asks for the id of each world before it serves, and an id that fails stops the start with an error that names the world. So after the restart, no world has a wrong id.

The alternative is the ask 1 of the issue: keep the failed names and ask again at the next event or call. It needs a check in the path of each event and each read of an id, for a disk that fails in one moment. The owner chose the error on 2026-12-29.

The two log lines of `world_ids.rs` that print a `JournalError` print its `cause()`.

### D5: The reports wait during the swap

`Presence` gets a `tokio::sync::RwLock<()>`. A report of a device holds it for reading from the read of the names of the list to the end of the store of the report. It does not hold it while it waits for the next message. A restore takes it for writing just before `finish`, and keeps it until the presence followed the new journal. So a report runs whole before the swap or whole after the new ids are there.

- A report before the swap holds the id of the old journal. The old journal has no event, so the report stores no position, and the presence drops the old current world when it follows.
- The restore holds the lock as an owned guard, and the guard moves into the task after the swap. A caller that leaves then does not free it early.
- A failed `finish` frees the lock at once.
- The restore waits for each session while it holds the lock. A session knows nothing of the presence, so the two cannot wait for each other (A4).

The alternative is a read of the ids from the journal while a restore runs. The report would then turn an id into a name with one table and the name into an id with another one, and the swap could still come between the two.

### D6: What enforces the rules, and the telemetry

Tests enforce each requirement; `tasks.md` names them. Review alone covers the text of the two pages, of the comment in the `.proto` file and of the two log lines. The change adds no entry point, no exit point and no seam, so it adds no span and no metric. `RestoreJournal` has its span, and an error marks it as today. No format of stored data changes, so there is no migration.

## Risks / Trade-offs

- [A script restores into a server that started without the flag] → It gets an error that names the flag. The owner accepted it on 2026-12-28.
- [The check of a large backup holds the reports up] → They wait for this one check, and then the server takes them. No other call waits.
- [The state `Restoring` never ends] → Only a `RestoreTurn` makes it, and its drop ends it, also after a panic of its task.

## Requirement map

| Requirement | Decision |
|---|---|
| A restore needs a server that waits for it | D1, D2, D3 |
| One restore runs at a time | D1, D2, D3 |
| A restore refuses a backup that does not check | D2 |
| A refused backup names its first bad line | D2 |
| Each journal has a journal id | D2 |
| A restore says that the journal cannot store an id | D3, D4 |
| A report during a restore uses the ids of the restored journal | D5 |

## Reuse

- The hold: `Portal::held` in `crates/mu-core/src/portal.rs`, which moves into `crates/mu-core/src/hold.rs` (new). The drop that ends a turn follows `FileRestore` in `crates/mu-core/src/journal/file.rs`.
- The errors of a restore: `status` in `crates/mu-server/src/backup.rs`.
- The names in a text: `listed` of `crates/mu-config/src/names.rs`, which the crate exports.
- The record of a restart: `records` in `crates/mu-server/src/control.rs`.
- A journal that refuses an id in a test: `NoId` in `crates/mu-server/tests/support/mod.rs`, which gets the journal that it wraps.
- The lock of the reports: the `RwLock` of `tokio`, which is a dependency already.
- The tests of a restore through the service: `restore_of` in `crates/mu-server/src/service.rs`.

## Invariants

- I1: At most one restore has the turn. Enforced: `crates/mu-core/src/hold.rs`. Test: `one_restore_has_the_turn`.
- I2: Only a server that waits gives a turn. Enforced: `crates/mu-core/src/hold.rs`. Test: `a_released_hold_gives_no_turn`.
- I3: A turn that ends early leaves the server waiting. Enforced: `crates/mu-core/src/hold.rs`. Test: `a_dropped_turn_waits_again`.
- I4: No world connects while an id of the list differs from the journal after a restore. Enforced: `crates/mu-server/src/service.rs`. Test: `an_id_that_the_journal_cannot_store_keeps_the_worlds`.
- I5: No report runs between the swap and the new ids, also if the client of the restore leaves. Enforced: `crates/mu-server/src/service.rs`. Test: `a_report_waits_for_the_new_ids` and `a_report_waits_after_the_caller_left`.
- I6: A restart of a server that waits turns no `autoconnect` off. Enforced: `crates/mu-server/src/serve.rs`. Test: `a_restart_while_the_server_waits_has_no_record`.

## Migration Plan

None.

## Not covered

- A stop of the server between the swap and the release. The next start reads each id from the restored journal.
- An error of `RestoreError::Swapped`, after which the server cannot open the restored file. It keeps its text and its rules. The ids and the presence stay as before the swap, the server waits again, as today, and the text says to start it again.
- A world that a person adds during a restore. The lock of an add and the refresh cover it, as before this change.
- A report with an old id of a world whose id failed. The list still holds that id, so the server can store the position. The journal holds no event of that world, so a client has no position to send.
- A client that sends an old world id after the restore. The server does not know the id, and the client reads the list again.
- A reader of the presence between the swap and the new ids. It gets a whole message after the new ids, as today.
- A connect of a world after an id that failed. Its error says that the server waits for a restore, and not that a restart helps. The error of the restore says that, and so does the log.
- An owner whose upload stops with no end. It keeps the turn until its connection ends, and the journal refused a second restore for this time before too.
