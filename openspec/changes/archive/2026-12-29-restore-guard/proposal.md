# Proposal

## Why

After a restore puts the backup in the place of the journal file, the server reads the id of each world again and then connects the worlds. If the journal refuses an id, if a second restore starts, or if a device reports at that moment, the server and the journal can disagree, and nothing tells the user. Issue #969 tracks this change, in Phase 2, and the change closes it.

## What Changes

- A restore needs a server that runs with `--wait-for-restore` and still waits. Each other server refuses it. A restore after the server released its worlds is refused too.
- One restore runs at a time, from its start until the server releases its worlds. The server refuses a second one.
- If the journal cannot store the id of a world after the swap, the restore ends with an error that names the world, and no world connects.
- A report of a device that arrives during the swap waits until the server has the new ids.
- Two log lines about the id of a world name the cause of the journal error.

## Choices that the owner notices

- A server that started without the flag refuses a restore, also with an empty journal. The person starts it again with the flag. The error is `the server does not wait for a restore: start it with mu server --wait-for-restore`.
- A journal with events, and a journal in memory, keep their errors of today. They come before the new refusal.
- A second restore while one runs gets `another restore of the journal runs`, the text of today. Between the swap and the release of the worlds, it gets the same text if the backup held no event. After a backup with events, it gets the error of a journal that holds events, as today.
- A restore that fails before the swap leaves the server waiting, as today. The person can send another one.
- After an id that the journal cannot store, the restored journal is in place. The error says to start the server again. With events in the journal, `mu server restart` starts a server that does not wait, and each world follows its `autoconnect`. After a backup with no event, the new server waits again, because its journal is empty.
- Nothing tries the id again in the background, and nothing undoes the swap.

Not tested: a disk that is really full. A test uses a journal that refuses the id.

## Differences from the convention of the field

None. The page of the guide already asks for a server that waits.

## Not in this change

- A restore into a server that connects its worlds.
- A new format of stored data, a new message or a new field of the API.
- The words "key" for the id in the spec `journal-backup`.

## Documentation

The guide `guides/journal-backup.md` and the decision page `decisions/ids-and-names.md` change. No command, verb, noun or word changes. The change gets one change note of the kind Changed and one of the kind Fixed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `journal-backup`: a restore needs a server that waits, one restore runs at a time, and an id that the journal cannot store ends the restore with an error. The scenarios of a refused backup name the server that waits.
- `event-journal`: a scenario of the journal id names the flag that its restore now needs.
- `device-presence`: a report during a restore stores its positions under the ids of the restored journal.

## Impact

- `crates/mu-core`: the hold of the portal gets a third state, and the refresh of the ids gives the names that failed.
- `crates/mu-server`: the call `RestoreJournal`, and the reports of the presence.
- A client of the API gets `failed_precondition` for a restore into a server that does not wait. The call had this code before for a journal with events.
