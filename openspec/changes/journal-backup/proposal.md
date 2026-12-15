# Proposal

Tracked by issue #573. It blocks #569 (rename a world), which brings the first migration of the journal, and #575 (import mu journal history).

## Why

The event journal holds the whole history of each world, and `mu` has no way to back it up or restore it. From 0.1.0 on, each change to the format of stored data ships a migration, and the first one changes the journal. A migration that fails, or a journal file that breaks, can then lose the history with no way back. The server can run on another machine, so the way back must go through the API and not through the file system of the server.

## What Changes

- New verb `mu journal backup <file>`. It asks the server for the whole journal through a new streaming API call, and writes it to `<file>` as JSON Lines. The first line is a header. It holds the format of the backup, the `mu` version, the journal id and the creation time of the journal. It also holds the anchor and the head of the chain. Each other line is one event with each field, its origin and its hash. The verb refuses a `<file>` that exists, and writes the file with the mode 0600.
- New verb `mu journal restore <file>`. It sends a backup to the server through a new client-streaming API call. The server checks the backup, writes a new journal file from it, and puts it in the place of its journal. The restored journal has the same journal id, numbers, hashes and origins as the backup.
- A restore needs a journal file that holds no events. A server with a memory journal refuses it.
- New flag `mu server --wait-for-restore`. The server starts and serves the API, but connects no world until a restore ends. Until then it refuses each connect. A start with the flag refuses a journal that holds events.
- After a restore, the server ends each open stream, and connects each world with `autoconnect`. A client that subscribes again sees the journal id of the backup.
- A JSON Schema file in the repository defines the lines of format 1 of the backup.
- The user documentation gets a page about the backup and the restore.

## Capabilities

### New Capabilities

- `journal-backup`: the backup of the event journal to a file of JSON Lines, with its format and schema. It also covers the restore of a backup, and a server that waits for a restore.

### Modified Capabilities

- `event-journal`: a journal file can get the journal id of a backup through a restore, so the requirement "Each journal has a journal id" changes.

## Not in this change

- An import, which gives the events of a backup new numbers in a journal that holds events. Issue #575 does it, and #576 imports the logs of other clients.
- A restore into a journal that holds events, and a restore that keeps the events of the target.
- A backup or a restore of a memory journal.
- A backup with no server: the verb reaches the server, as each other verb that needs the journal.
- Compression or encryption of the backup file.
- A partial backup, such as a backup of one world or of a range of events.
- The first migration of the journal. Issue #569 brings it.

## Choices that the owner will notice

- If no server runs, `mu journal backup` starts one, as the other verbs do. `mu journal restore` never starts a server, because such a server connects its worlds and records events. It fails and says how to start the server with `--wait-for-restore`.
- The backup file holds the history in plain text. The journal masks the stored password of each world, so the file holds no password that `mu` knows. Each other line stays as it was typed.
- `<file>` of `-` is not stdout. Each backup goes to a file, so that its mode can be 0600 and a failed backup leaves no partial file.
- The backup takes the events up to the last event at the start of the call. Events that the server records during the backup are not in it.
- The backup writes the time of an event as a decimal string of nanoseconds. Many JSON readers lose precision on a JSON number of that size.
- A restore of format 1 reads only the format of this change. A later format adds a reader and keeps this one.
- `--wait-for-restore` waits with no time limit. A stop of the server ends the wait.
- A restore refuses a backup whose chain does not match, and names the first bad line. The journal then stays as it was.
- After a restore, the clients reset their history, because the journal id changed.

## Differences from the convention of the field

- Backup tools for SQLite usually copy the database file. This backup writes the events as JSON Lines. So it reaches a remote server through the API, and a later build with another file format still reads it.

## Impact

- `crates/mu-proto/proto/mu/v1/portal.proto`: two new calls, `BackupJournal` (a server stream) and `RestoreJournal` (a client stream).
- `crates/mu-core/src/journal/file.rs`: a read of each stored field, a check of a backup and the build of a journal file from it.
- `crates/mu-core/src/portal.rs` and `crates/mu-server`: the wait for a restore, the swap of the journal, and the end of the open streams.
- `crates/mu-client`: the two calls.
- `crates/mu-cli`: the verb `mu journal` and the flag `--wait-for-restore`.
- A new JSON Schema file, and a new dev-dependency to check the backup against it.
- `docs/`: a guide page, and a line about the backup in the decision page for the journal storage.
