# Design

## Context

See proposal.md for the reasons. The server keeps its journal in one SQLite file through `FileJournal` in `crates/mu-core/src/journal/file.rs`. The open takes the lock `<file>.lock` and sets `locking_mode = EXCLUSIVE`, so no other process can read the file while the server runs. Each row holds the fields of an event, its origin and its SHA3-512 hash. The decision page for the journal storage states the encoding of the chain. The portal holds the journal as `Arc<dyn Journal>`, and the trait `Journal` in `crates/mu-core/src/journal.rs` has no read of the origin or the hash. The API is Connect over HTTP/2 on a Unix socket, and the crate `connectrpc` serves both server streams and client streams. `serve` in `crates/mu-server/src/serve.rs` starts the portal and then calls `Portal::connect_at_start` in a task. A client that sees its stream end subscribes again by itself, and a new journal id resets its history.

## Goals / Non-Goals

**Goals:**

- A backup and a restore through the API, with an exact copy of the identity of the journal.
- One reader for each format version of a backup, so that a later journal format still reads format 1.

**Non-Goals:**

- A backup of the SQLite file itself, with the online backup of SQLite.
- A check of the backup in the CLI. The server is the one place that checks the chain.

## Decisions

### D1: Two API calls carry the backup, and the CLI owns the JSON Lines

`BackupJournal` is a server stream. Its first message is the header: the journal id, `created_ms`, the anchor, `last_seq`, `last_hash` and the server version. Each other message holds a page of stored events, each with its origin and its hash. `RestoreJournal` is a client stream with the same messages in the other direction, and it answers with the count of events and the journal id.

The CLI turns each message into one JSON line and back, with `serde` and `serde_json`. So the format of the file lives in one module of `mu-cli`, and the server knows only the API messages. Each event message of a restore carries the line number that the CLI read it from, so an error of the server names the line.

Alternative: the server streams the JSON text. Rejected, because the API then carries a file format. A second client in another language then parses text instead of messages.

### D2: The journal gets a read of its stored rows and a restore, behind the trait

`Journal` gets two methods with a default that refuses: `stored(from, limit)` gives the rows with origin and hash, and `restore()` gives a `Restore` that takes the header, then each event, then `finish`. `MemoryJournal` keeps the defaults, so a memory journal refuses both with one error text. `FileJournal` implements both.

`stored` reads under the lock of `append`, a page at a time. A third method, `head()`, gives the header fields: the journal id, `created_ms`, the anchor, `last` and the last hash, all read under one lock. The backup call reads `last` first, and pages up to that number only, so events of a later append do not enter the backup.

Alternative: the server opens a second connection to the file. Rejected, because the journal uses the exclusive locking mode.

### D3: A restore writes a new file beside the journal and swaps it under the lock

If `last` or the anchor is above 0, `FileJournal::restore` refuses at once. It makes `<file>.new` with the mode 0600, the schema, the format and the `meta` rows of the header. It uses the steps of `create`, which removes a stale `<file>.new` with its `-journal` and `-wal` files first. `write_schema` takes the journal id and the creation time as arguments, so `create` and the restore write the `meta` rows in one place. It inserts each event in one transaction. For each event, it computes the hash from the hash before it. It refuses at the first hash that does not equal the hash of the backup. `finish` refuses a chain that does not end at `last_seq` with `last_hash`, then commits. Then it runs `check` on `<file>.new`, the same check that the open runs: the genesis at anchor 0, numbers with no gap, readable rows and the whole chain. Only a file that passes `check` goes on to the swap, so the reopen after the rename cannot fail on the content.

Then, under the lock of `append`, it checks again that the journal holds no event. It closes the connection of the journal, renames `<file>.new` to the file and syncs the directory, with one helper that `create` also calls. Then it opens the file again with the open pragmas and the check of the chain. If the close or the rename fails, it opens the old file again, and the error says what failed. The rename is the point of no return: if the open after it fails, the error says that the restored file is in place and that the server must start again. A refused or dropped restore deletes `<file>.new` and its side files. A crash leaves a `<file>.new`, which the next open deletes first.

The journal id moves from a plain field into the state under the lock, because a restore changes it. The doc comment of `Journal::journal_id` changes to say that a restore can change it.

Alternative: the server writes into the open file. Rejected, because a failed restore must leave the empty journal as it was, and a long upload must not hold the lock of `append`.

### D4: A restore ends each open stream through a new live channel

The live channel of the journal is a `broadcast::Sender` under the lock. The swap puts a new sender in its place and drops the old one. Each open receiver then gets `Closed`, and the stream of each subscriber ends. A client subscribes again, and the first message carries the new journal id.

The task `run_server_handlers` in `crates/mu-core/src/portal.rs` also holds a subscription. Today a closed channel stops it for good. It changes to subscribe again after a restore, so the server handlers go on. The journal keeps the last number of the latest restore in `Journal::restored_last`, and the task goes on from that number plus 1. So an event that the journal records before the task wakes still reaches the handlers.

Alternative: a flag that each stream reads. Rejected, because a closed channel already ends a stream.

### D5: The portal holds each connect while the server waits for a restore

`Portal` gets a hold: `Portal::start_held` sets it before the sessions start, and `Portal::release()` ends it after a restore. The hold sits in the connect of the session in `crates/mu-core/src/session.rs`, beside its `stopped` flag. So each path to a connect passes it: `Portal::connect`, `Portal::connect_as_server` at the start, an add and a reload. A held connect fails with a new `PortalError::WaitsForRestore`, which the API maps to `failed_precondition`. The start, an add and a reload treat that error as a skip, with no notice.

While the hold is on, a session also records no event. It keeps the notes of each load of its scripts and records them at the release. So a script that fails to load records its error after the release. A reload while the hold is on changes the settings of a session with no `settings changed, applied` line. So a held journal stays empty, whatever the worlds hold. `release` connects each world with `autoconnect` that the portal has at that time, as `connect_at_start` does.

`serve` takes the flag. With it, `serve` refuses a journal whose `last` is above 0 before the API serves, holds the portal and does not call `connect_at_start`. `mu server restart` keeps the flags of the process. So a restart drops the flag when the journal holds events, because only a restore or a released server put them there. A held server also skips the record of its restart, which says that each world is down, so a restart while it waits keeps the `autoconnect` of each world. The restore call calls `release` after a restore that passes. When the journal holds no event, a restore into a server with no hold also works.

Alternative: a server that starts with no world. Rejected, because the user then must restart the server after the restore.

### D6: The backup file is written beside its target and kept only when it is whole

The CLI writes into a `tempfile::NamedTempFile` in the directory of `<file>`, with the mode 0600, and keeps it with `persist_noclobber` after the last message. This is the pattern of `write_new` in `crates/mu-server/src/write.rs`. So a file that exists is never replaced, a failed backup leaves no file, and the target appears whole. The CLI also refuses an existing `<file>` before it calls the server.

Alternative: write to `<file>` at once. Rejected, because a failed stream then leaves a partial backup that looks whole.

### D7: The schema file lives beside the code that writes the lines

`crates/mu-cli/schemas/journal-backup-v1.schema.json` is a JSON Schema, draft 2020-12, with one `oneOf` for the header and the event line. A test of `mu-cli` writes a backup with each kind and each source. It checks each line with the crate `jsonschema`, a dev-dependency with no default feature. The change does not claim to implement JSON Schema. It publishes one schema and checks its own output against it.

Alternative: write the schema by hand with no check. Rejected, because the schema and the writer then drift apart.

### D8: The restore verb never starts a server, and the backup verb does

`mu journal backup` reaches the server with `Reached::first` and an empty first call, which starts a server as the other verbs do. The stream then runs outside the bound of the server wait, because a large journal takes longer than 5 seconds. Instead, each message of the stream has the bound of the server wait, so a server that stops answering still fails the backup. `mu journal restore` calls the server of `--server` or the default socket, and on no answer fails with a text that names `--wait-for-restore`. A started server connects its autoconnect worlds and records events. So it can never take the restore.

## Requirement map

| Requirement | Decision |
|---|---|
| mu journal backup writes the journal to a file | D1, D2, D6, D8 |
| A backup holds the events up to its start | D2 |
| The header of a backup names the journal | D1 |
| An event line holds each field of the event | D1 |
| The repository defines the lines of a backup with a JSON Schema | D7 |
| A backup refuses what it cannot write | D2, D6 |
| mu journal restore puts a backup in the place of an empty journal | D1, D3 |
| A restored journal keeps the identity of the backup | D3 |
| A restore refuses a journal that holds events | D2, D3 |
| A restore refuses a backup that does not check | D1, D3 |
| A refused backup names its first bad line | D1, D3 |
| mu journal restore starts no server | D8 |
| A server can wait for a restore | D5 |
| The worlds connect after a restore | D5 |
| A wait for a restore needs a journal with no events | D5 |
| A restart keeps the wait only while the journal is empty | D5 |
| A restore ends each open stream | D4 |
| Each journal has a journal id | D3 |

## Reuse

- The two calls follow `Subscribe` and `WatchConfig` in `crates/mu-proto/proto/mu/v1/portal.proto` and `crates/mu-server/src/service.rs`.
- The client calls follow `subscribe` in `crates/mu-client/src/lib.rs`.
- The new file of a restore follows `create` and `write_schema` in `crates/mu-core/src/journal/file.rs`, and its check follows `check` and `link` in the same file.
- The verb follows `crates/mu-cli/src/world.rs` for its arguments and its reach of the server through `crates/mu-cli/src/reached.rs`, and lives in `crates/mu-cli/src/journal_verb.rs` (new).
- The JSON Lines module lives in `crates/mu-cli/src/backup_format.rs` (new), with `serde` and `serde_json` as `crates/mu-cli/src/world_import.rs` uses them.
- The schema file is `crates/mu-cli/schemas/journal-backup-v1.schema.json` (new).
- The flag follows the other flags of `crates/mu-cli/src/server.rs`, and the hold lives in `crates/mu-core/src/portal.rs`.
- The temporary file uses the crate `tempfile`, as `crates/mu-server/src/write.rs` does. `crates/mu-cli/Cargo.toml` names it only under `[dev-dependencies]` now, so the change also adds it to `[dependencies]`.
- The crate `jsonschema` enters `[workspace.dependencies]` of `Cargo.toml`, and `crates/mu-cli/Cargo.toml` names it under `[dev-dependencies]`. `crates/mu-cli/tests/workspace_boundary.rs` gets it in the allowed crates of mu-cli.
- The round-trip property test follows the `proptest!` tests of `crates/mu-cli/src/restart.rs`.
- The guide page is `docs/src/content/docs/guides/journal-backup.md` (new), beside the other guides in `docs/src/content/docs/guides/`.

## Invariants

- I1: A refused or failed restore leaves the journal file, its id and its events as they were. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `a_refused_restore_keeps_the_journal` in `crates/mu-core/src/journal/file.rs`.
- I2: A restored journal holds the journal id, numbers, origins and hashes of its backup. It passes the check of the chain at the next open. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `a_restore_copies_the_identity` in `crates/mu-core/src/journal/file.rs`, and `restore_into_a_new_journal` in `crates/mu-cli/tests/journal_backup.rs`.
- I3: A restore never replaces a journal that holds an event. This holds also for an event that arrives during the upload. Enforced: the second check under the lock in `crates/mu-core/src/journal/file.rs`. Test: `an_append_during_a_restore_refuses_it` in `crates/mu-core/src/journal/file.rs`.
- I4: A backup never holds an event past the `last_seq` of its header. Enforced: `crates/mu-server/src/backup.rs`. Test: `a_backup_stops_at_its_head` in `crates/mu-server/src/backup.rs`.
- I5: The backup verb never replaces a file, and never leaves a partial one. Enforced: `crates/mu-cli/src/journal_verb.rs`. Test: `a_failed_stream_leaves_no_file` in `crates/mu-cli/src/journal_verb.rs`.
- I6: While the server waits for a restore, no world connects. Enforced: the connect of the session in `crates/mu-core/src/session.rs`, with the hold that `crates/mu-core/src/portal.rs` sets and releases. Test: `an_autoconnect_world_waits` in `crates/mu-cli/tests/journal_backup.rs`.
- I8: A held journal records no event until the release. Enforced: `crates/mu-core/src/session.rs`. Test: `a_held_world_with_a_bad_script_records_nothing` in `crates/mu-cli/tests/journal_backup.rs`.
- I9: The server handlers go on after a restore. Enforced: `crates/mu-core/src/portal.rs`. Test: `server_handlers_go_on_after_a_restore` in `crates/mu-core/tests/restore_hold.rs`.
- I7: Each line of a backup matches the schema file. Enforced: `crates/mu-cli/src/backup_format.rs`. Test: `a_backup_matches_its_schema` in `crates/mu-cli/tests/journal_backup.rs`, and `edge_lines_match_the_schema` and `each_kind_and_source_matches_the_schema` in `crates/mu-cli/src/backup_format.rs`.

## Not covered

- A crash of the system during the rename of a restore. The rename is atomic, and the next start checks the chain, so the file is the old one or the new one.
- A backup file that another program changes and that still checks: the chain proves only that the events match each other and the journal id. A signature is later work.
- A restore that the user stops with Ctrl+C: the server drops the restore and deletes `<file>.new`. No test sends the signal.
- A `WatchConfig` stream does not end at a restore, because it carries no journal data.
- A very large backup in one transaction. SQLite keeps it in its WAL, so the cost is disk space, not memory.

## Risks / Trade-offs

- [A swap can fail after the close of the old connection, with no journal open] → The swap opens the old file again. If that open fails too, each append fails with the error of the journal. The existing rules report and handle that error.
- [The hold refuses each connect with no time limit] → The status line of a client shows the refusal. The guide page says how to end the wait.
- [A stored row that does not read stops a backup] → The backup fails with the error of the row. The check of the chain at the start does the same.

## Migration Plan

None. The change adds verbs and a flag, and changes no stored format.

## Open Questions

None.
