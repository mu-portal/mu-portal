# Design

## Context

See `proposal.md` for the reasons and for the list of what a player sees. The answers of the owner are in `clarify.md`.

Five places hold the id of a world today:

- The character file `characters/<game>/<character>.toml` and the directory `scripts/characters/<game>/<character>/`.
- The secret item that the server made. A Keychain item has the id as its account. A 1Password item has it in the title and in the field `world`.
- The table `[world-layouts]` of each client layer file.
- The journal file. The column `events.world` holds the id as text, and the hash chain covers that text.
- The memory of the engine and of each client.

The journal on `main` has the format 1. The file `crates/mu-core/src/journal/file.rs` writes its schema by hand, and no migration library is in the workspace. A backup of the version 1 holds each hash of the format 1.

The workspace pins `rusqlite` 0.44.0. The crate `rusqlite_migration` 2.9.0 needs `rusqlite` 0.43. The crate `refinery` 0.10.0 needs `rusqlite` 0.40 or older. I read both facts on crates.io on 2026-12-15.

## Goals / Non-Goals

**Goals:**

- One command moves each stored thing of a world to the new id, or it moves nothing.
- The journal stores a key for each world, so a rename changes one row and no hash.
- A journal file of the format 1 opens with the new build and loses no event.
- The migration functions are callable with no server, so the later doctor verbs can call them.

**Non-Goals:**

- No `mu doctor` and no migration verb. A later change builds them.
- No resume of a rename after a crash of the server. The part D12 names the state that each crash leaves and the repair.
- No rename event in the journal, and no rename of a connected world.
- No downgrade. An older build refuses a file of the format 2.

## Decisions

### D1: The journal stores a world key

The format 2 adds one table and changes one column:

```sql
CREATE TABLE worlds (
    key  BLOB PRIMARY KEY NOT NULL CHECK (length(key) = 16),
    name TEXT NOT NULL UNIQUE
) STRICT, WITHOUT ROWID;
-- events: the column `world TEXT` becomes `world_key BLOB NOT NULL`
CREATE INDEX events_world ON events (world_key, seq);
```

The key is a ULID of 16 bytes, from the `ulid` crate that the journal uses for event ids. The journal makes the row at the first append for a world name. The connection state `Inner` keeps a map from name to key, which the open fills from `worlds`. A read joins `worlds` and gives the current name, so `Event.world` keeps its type and each caller stays as it is.

The schema declares no foreign key, because the journal does not turn on `foreign_keys`. The check of the open reads each event, so it also makes sure that each `world_key` has a row in `worlds`.

Alternative: keep the name in `events` and rewrite each row at a rename. This breaks the chain at each rename, and the owner refused it.

### D2: The chain of the format 2 covers the key

The function `link` hashes the same fields in the same order as today. Field 5 changes from the length-prefixed world text to the 16 key bytes. The genesis text becomes `mu-journal-v2`, so no hash of one format is valid in the other. The functions `link_v1` and `genesis_v1` keep the old encoding. Only the migration and the restore of a version 1 backup call them.

The check of the open (`check`) reads the format 2 only. A file that the open reaches is always of the format 2, because D4 runs first.

### D3: The migration runs through rusqlite_migration, and rusqlite goes back to 0.43

The workspace adds `rusqlite_migration` 2.9.0 (Apache-2.0, on the allow list of `deny.toml`) for `mu-core`. The workspace pins `rusqlite` to 0.43.0 again, as it was before the last bump. The owner chose this in Q1 of `clarify.md`. `renovate.json` gets a package rule that holds `rusqlite` below 0.44, and its description names the reason. A follow-up issue lifts the pin after the library supports the newer release.

The module holds one list of migrations, and the list is the only source of the schema:

- M1 is the SQL of the format 1, as `write_schema` writes it today.
- M2 is the SQL of D1 and a Rust hook. The hook gives each distinct world name a new key and writes each row with the hash of D2.

The type `Rekey` in `migrate.rs` does this work for one row at a time. It keeps the map from name to new key and the last hash of both chains. It checks the row with `link_v1` and gives the key and the hash of D2. The hook of M2 and the restore of a version 1 backup (D7) both call it, so the conversion has one implementation.

The library keeps the count of applied migrations in `user_version`. The format number of the journal is that count, so a file of the format 1 already has the right value. A new journal file runs both migrations on an empty file and then writes its `meta` rows. So a new file and a migrated file have the same schema.

The library runs every pending migration in one transaction. A hook that fails rolls back M2, and the file keeps the format 1.

Alternative: a migration runner of our own. The rule for stored data forbids it. Alternative: wait for a library release for `rusqlite` 0.44. No such release is planned in the repository of the library.

### D4: A migration writes beside the journal file and swaps last

The new module `crates/mu-core/src/journal/migrate.rs` holds the steps. The helpers of `file.rs` that it calls become `pub(super)`. `FileJournal::open` calls it under the lock `<file>.lock`, after it refused links and leftover files, and before `connect`. The steps for a file of the format 1 are:

1. Open the old file with `NO_CKPT_ON_CLOSE` and check its chain with `link_v1`. A bad chain ends the open with the error of today, and nothing is written.
2. Close the old file with a checkpoint, so the file holds each page and no `-wal` file stays.
3. Remove a stale `<file>.new` and a stale `<file>.format-1.part`.
4. If `<file>.format-1` exists, compare its bytes with the old file. Different bytes end the open with an error that names the copy.
5. Copy the old file to `<file>.new` and run the migrations of D3 on the copy.
6. Check the chain of `<file>.new` with `check`, and compare its event count and last sequence number with the old file. Then close it.
7. If no copy exists, copy the old file to `<file>.format-1.part` with the mode 0600, sync it, and rename it to `<file>.format-1`.
8. Rename `<file>.new` over `<file>` and sync the directory, with the helper `sync_dir` of today. After the rename, the journal file has the new format. So a directory that does not sync gives a warning, and the open goes on. The server still writes the line of the migration. The helper `swap_in` fails the open in that case, so the migration does not use it.
9. Write one line to stderr through `tracing::warn!`, as the open does for other notices.

The rename of step 8 is the only step that changes the journal file. A failure or a crash before it leaves the old file as it was, and the next open runs the steps again. A crash after step 7 leaves a copy with equal bytes, which step 4 accepts. A crash after step 8 leaves a file of the format 2 and its copy.

The four items that the page `contributing/stored-data` asks for are:

1. The migration: the format 1 to the format 2. Each value of the format 1 has a place in the format 2. Only the hashes change.
2. The library: `rusqlite_migration`.
3. The copy: `<file>.format-1`, beside the journal file, made in step 7. The server never deletes it and never replaces it.
4. The test with old data: the file `crates/mu-cli/tests/fixtures/journal-format-1.db.hex`. It holds, as hexadecimal text, the bytes of a journal file that the build of `main` before this change made. The tests of task group 3 write those bytes to a new file, and open that file with the new build.

The way back for a player is in the guide: stop the server, and put the copy in the place of the journal file with the older build. A second way is a version 1 backup, which the new build restores (D7).

Alternative: change the file in place inside one transaction. SQLite makes this atomic, but the owner asked for a new file beside the old one and a swap at the end.

### D5: The migration functions work with no server

`migrate.rs` gives two public functions:

- `state(path)` reads the header with no lock. It answers `Missing`, `Current`, `Pending { from, to }`, `TooNew { found, supported }` or `NotAJournal`.
- `run(path, lock)` does the steps of D4 for a caller that holds the lock of the file.

Both have a caller in this change. `FileJournal::check_header` calls `state`, and `FileJournal::open` calls `run`. The later doctor verb calls `state` to report, and its fix mode takes the lock and calls `run`. A later verb that only reports needs no new code in `mu-core`.

A file with data and the format 0 is `NotAJournal`, because no build writes one. `check_header` passes `Missing`, `Current` and `Pending`, and it fails the two other answers. So `mu server --check` and the check before a restart accept a file that the next start migrates.

### D6: The Journal trait renames the history of a world

The trait `Journal` gets `rename_world(&self, old: &WorldId, new: &WorldId) -> Result<(), JournalError>`. The trait is a seam with two shipped implementations, `FileJournal` and `MemoryJournal`.

- `FileJournal` first refuses a new id that has a row in `worlds`, also for an old id with no event. It then updates one row in a transaction. Last, it moves the entry of its name map, so the next append for the new id uses the same key.
- `MemoryJournal` rewrites `event.world` in its queue under its lock, and refuses a new id that an event holds.
- Both give the new error `JournalError::WorldHasEvents` for a new id with events. A world with no event is a success with no write.

The contract tests in `crates/mu-core/src/journal/contract.rs` get six functions, one for each scenario of the requirement that needs no file. The macro `journal_contract!` runs them for both implementations. The scenario of the reopen is a unit test of the file journal.

No event is appended for a rename. The live stream therefore needs no new message.

### D7: A backup gets the version 2, and a restore reads both versions

`backup_format::VERSION` becomes 2. Each event line gets `world_key`, a ULID of 26 characters, beside `world`. The new file `crates/mu-cli/schemas/journal-backup-v2.schema.json` defines the lines, and the file of the version 1 stays.

The API changes are additive:

- `StoredEvent` gets `bytes world_key = 13`.
- `JournalHeader` gets `uint32 version = 8`. A value of 0 means the version 1, which is what an older client sends.

`Journal::stored` gives the key with each row. `Journal::head` gives the map from key to name with the head, under the same lock. A backup writes `world` of each line from that map, and not from the row. So a rename during a backup changes no line, and each line has the id at the start of the backup.

The restore of `FileJournal` gets the version with the header:

- For the version 2, it checks each line with `link` and writes the rows and the `worlds` table as they are.
- For the version 1, it checks each line with `link_v1`. It then gives each world name a new key and writes each row with the hash of D2. The header check of the end compares `last_hash` in the version 1 encoding.

Both paths end in the `check` and the swap that the restore uses today. A line with a key of two names, or a name of two keys, is a bad line. The reader of a line gets the version of the header. A version 2 line with no `world_key` is a bad line, and so is a version 1 line with one.

### D8: A rename is one store operation with ordered steps

`Store::rename_world` in `crates/mu-server/src/store/rename.rs` runs under `store.reload.lock()`, as `add_world` and `remove_world` do. It first runs every check of D9 and writes nothing. It then runs these steps:

| Step | Action | Undo |
|---|---|---|
| S1 | Retire `<old>` in the engine. | Add `<old>` again, with no connect. |
| S2 | Store the new secret item (D10). | Delete the new item. |
| S3 | Copy the game file and the game scripts, for a new game only. | Delete the copies. |
| S4 | Write the character file of `<new>` with `write_new`. | Delete the new file. |
| S5 | Rename the scripts directory of the character. | Rename it back. |
| S6 | Rewrite the layout keys (D11). | Write the old bytes of each file again. |
| S7 | Call `rename_world` of the journal. | None. This step is the commit. |
| S8 | Delete the character file of `<old>`. | None. |
| S9 | Read the directory again and add `<new>` to the engine. | None. |
| S10 | Delete the old secret item. | None. |

Each finished step pushes its undo on a list. If a step from S1 to S7 fails, the store runs the list in the reverse order. The error names the failed step. An undo that fails adds the path or the reference that it left to the error, and the other undo steps still run.

S7 is the last step that can undo, so the journal never needs a rename back. If a step from S8 to S10 fails, the response carries a notice, and the command exits with status 1. The rename stays.

S1 runs first, so no client can connect `<old>` during the rename. If the engine answers `Retired::Stays`, the world connected after the checks. The store then adds it again and refuses the rename. The undo of S1 passes a setup with `autoconnect` off for that one call, so an undo connects nothing.

S9 adds `<new>` through `WorldEdit::Add`, as a reload does for a new file. So a world with `autoconnect` connects, as after `mu world add`. The store changes only the entries of `<old>` and `<new>` in its maps `applied` and `served`.

Each step that touches a file or the secret store runs in `blocking`, as the steps of `add_world` do.

Alternative: write an intent file first and resume after a crash. It adds a new stored format for a window of a few milliseconds. The part D12 covers the crash with a documented repair.

### D9: The checks run before the first write

A refusal comes from one of these checks, in this order. Each is one item of the refusal list of the proposal.

1. The server does not wait for a restore. The handler asks the engine before it calls the store. It answers with `PortalError::WaitsForRestore`, which `crates/mu-server/src/convert.rs` maps to `failed_precondition`.
2. The configuration directory exists.
3. `<old>` is not in the map `leaving`. A world there gets the refusal of a world that is not disconnected.
4. `<old>` is in the map `applied` with a character file, and it is no fake world.
5. `<new>` differs from `<old>`. No world `<new>` is in the engine, in `applied` or in the files.
6. The status of `<old>` is disconnected.
7. No path of `<old>` that the rename moves or copies is a symbolic link. `fs::symlink_metadata` reads each one.
8. No file and no directory is at a path that the rename writes. A lookup with another letter case counts on a file system that ignores case.
9. If the game of `<new>` has a game file, the world resolves on that file. Its host, its port and its TLS value equal those of `<old>`. The TLS value is `tls.enabled` and `tls.pin`.
10. The world `<new>` resolves on a copy of the snapshot that holds the planned files.
11. Each client layer file reads as TOML.
12. The journal holds no event under `<new>`. The store asks with `read_world` and a limit of 1.
13. The server learns whether it made the secret item. If it made the item, the server has a store for passwords, and the store reads the password now.

The CLI parses both ids with `WorldId`, so a bad id is a usage error with status 2. The API refuses a bad id with `invalid_argument`.

### D10: The secret item moves by a read, a store and a delete

The trait `PasswordStore` keeps its four methods. The rename calls `owns` for the reference of `<old>`. For an item that the server made, it reads the password through `SecretStore::get`. S2 calls `store` with the `ItemInfo` of `<new>`, and S10 calls `delete` for the old reference. The new item goes to the store that `[secrets].store` names, as for `mu world add`. So an old Keychain item moves to 1Password on a server that now uses 1Password. The character file of `<new>` gets the reference that `store` returned.

For a reference that the server did not make, S2 and S10 do nothing, and the character file of `<new>` holds the same reference.

The call `owns` needs no store for an `env:` reference and for a Keychain reference. For an `op://` reference it reads the item with `op item get`, as `mu world remove` does. If that call fails, the server does not know whether it must move the item, and the rename is refused before the first write. The other choice is to keep the reference and go on. An item that the server made then keeps the id of `<old>` in its fields. A later `mu world remove` of `<new>` does not delete such an item, so it stays in the vault. `mu world remove` goes on after the same error, because a remove has no later step that needs the answer.

Alternative: a new trait method that renames an item in place. The Keychain has no rename of an account. A new item and a delete also keep the old item until the rename is safe.

### D11: The layout keys move in each client layer file

The store lists the layer files under `clients/` as the layout code does. For each file that holds the key `<old>` in `[world-layouts]`, it builds the new text with `toml_edit`: the entry of `<old>` gets the key `<new>`, and an entry of `<new>` is removed. The comment lines above a removed entry stay in their place. For a file that holds only the key `<new>`, it removes that entry. It writes each changed file with `write_whole` of `crates/mu-server/src/write.rs`. The undo of S6 holds the old bytes of each file.

A key of a game is never changed. A rename into a new game therefore does not copy the layout of the old game.

### D12: What a failure and a crash leave

A failure of a step is covered by D8. A crash of the server or of the machine runs no undo. This table names each state and its repair. The guide repeats it.

| Crash after | State | Repair |
|---|---|---|
| S1 | Nothing is written. | Start the server. |
| S2 | An extra secret item of `<new>` exists. | Delete the item in the secret store. |
| S3 or S4 | Both character files exist, and the scripts are at `<old>`. | Run `mu world remove <new>`. |
| S5 or S6 | Both character files exist, and the scripts are at `<new>`. | Move the scripts directory back, then run `mu world remove <new>`. |
| S7 | Both character files exist, and the history is at `<new>`. | Run `mu world remove <old>`. |
| S8 or S9 | Only `<new>` exists. The old item stays. | Delete the old item in the secret store. |

In the row for S5 or S6, the player must move the scripts first. `mu world remove` deletes the scripts directory of the world that it removes.

### D13: The API and the verb

`PortalService` gets `RenameWorld`. The request holds `world` and `new_world`. The response follows `AddWorldResponse`: `written` for the copied game file, `world` and `failures`. The `WorldChange` names `<new>` and has the new kind `WORLD_CHANGE_KIND_RENAMED` of `WorldChangeKind`. The verb prints `<old>` from its arguments.

`WorldCommand` gets `Rename { old, new }`. Its function follows `remove()` in `crates/mu-cli/src/world.rs`: `store_reached`, the lines, `warn_failures` and `finished`. The stdout is the line `<old>: renamed to <new>`. For a new game, the path of the copied game file comes first.

The handler in `crates/mu-server/src/service.rs` uses `traced("RenameWorld")` as each other handler does.

### D14: Telemetry

The exit point `RenameWorld` gets the API span `mu.v1.PortalService/RenameWorld` from `traced`, with `mu.world` set to the old id. The duration metric of the API covers it by its method label. It gets no metric of its own, because a rename is a rare call and no hot path.

The migration is a new entry into stored data. It gets the span `journal.migration` with the attributes `mu.journal.format.from` and `mu.journal.format.to`. The telemetry of the server starts before `open_journal` in `crates/mu-cli/src/server.rs`, so the span exports. It gets no metric, because it runs once for each file. The row goes into the Names table of `decisions/telemetry.md`.

The span carries no path and no event text. `Journal::rename_world` gets no span of its own, because it is one row update inside the API span.

### D15: Documentation and the model

The change updates these pages:

- `guides/configuration.md`: the verb, what moves, the refusals and the repair table of D12.
- `guides/journal-backup.md`: the version 2, a restore of the version 1, the copy `<file>.format-1` and the way back.
- `decisions/journal-storage.md`: the format 2, the table `worlds`, the encoding of D2 and the open steps of D4.
- `contributing/stored-data.md`: the part "How a migration runs" names the library, the list of migrations and the functions of D5.
- `decisions/telemetry.md` and `decisions/configuration-ownership.md`: the new span and the new call.

- `guides/secrets.md` and `architecture/server-and-clients.mdx`: the item that moves on a rename, and the call `RenameWorld` in the table of the calls.

The architecture model keeps its containers. The change adds no container and builds no planned part of the target model. The labels of four relations in `architecture/model.c4` name the rename and the call `RenameWorld`.

### D16: What enforces each rule

| Rule | Enforced by |
|---|---|
| A stored format change ships a migration through a library. | The tests of task group 3 on the fixture of the format 1. |
| The library and its license. | `cargo deny` in `mise run check`, and the test `workspace_boundary`. |
| `rusqlite` stays at 0.43 while the library needs it. | The Renovate rule, and Cargo, which refuses two versions of `libsqlite3-sys`. |
| A new file and a migrated file have one schema. | The unit test `a_new_file_and_a_migrated_file_have_one_schema`. |
| Both journal implementations follow one contract. | The contract tests of D6. |
| A backup matches its schema file. | The test `a_backup_matches_its_schema`, which exists and moves to the version 2. |
| A docs page names no issue. | Review alone, with the brand and docs checks of `mise run check`. |
| Made-up names only in tests and fixtures. | Review alone. |

## Risks / Trade-offs

- [The bundled SQLite of `rusqlite` 0.43 is 3.54.1, which compiles a cached statement again on each use] → The journal uses `prepare_cached`. The effect is time only, and no wrong result. Task 1.4 measures the append rate on both pins. The owner decides at the plan review.
- [A migration needs disk space for three copies of the journal] → A full disk gives an error with the path. The old file stays, and the guide states the need.
- [A large journal makes the first start slow] → The steps are linear in the event count. The line on stderr names the migration, so the wait has a reason.
- [A failed step makes an attached client see `<old>` leave and come back] → Only a failed write does this, and a refusal does not. The world comes back with empty panes in the terminal client.
- [An old backup has other hashes than the journal that it restores] → The journal id, the numbers, the ids and the origins stay. The guide says that a new backup is due after the migration.
- [A crash between S2 and S9 needs a repair by hand] → D12 and the guide name each repair. The window is a few file operations long.
- [The documentation and the source of `rusqlite_migration` differ on the hook order] → Task 1.2 reads both at the pinned version. M2 relies only on the order that a test of ours shows.

## Migration Plan

1. The pull request lands the pin, the library, the format 2 and the rename together.
2. At the first start of the new build, each server migrates its journal file and keeps the copy.
3. A player who needs the older build stops the server and puts `<file>.format-1` back. Events after the migration are then lost, unless the player keeps the format 2 file.

## Requirement map

| Requirement | Decision |
|---|---|
| mu world rename gives a world a new id | D8, D13 |
| A rename moves the scripts of the character | D8 |
| A rename into a new game copies the game | D8, D9 |
| A rename into a game that exists keeps the connection | D9 |
| A rename moves the item that the server made | D10 |
| A rename keeps a reference that the server did not make | D10 |
| A rename gives the layout entries the new key | D11 |
| A rename keeps the history of the world | D6, D8 |
| A rename refuses a world that is not disconnected | D9 |
| A rename refuses a world that it cannot move | D9 |
| A rename refuses an id that it cannot take | D9, D13 |
| A rename refuses an id that the journal knows | D6, D9 |
| A rename refuses an item that it cannot check | D9, D10 |
| A rename refuses a server that cannot do it | D9 |
| A failed step undoes the steps before it | D8 |
| A rename that the server cannot finish exits with status 1 | D8, D13 |
| A rename applies only its own world | D8 |
| Only a reload or a world write applies the worlds | D8 |
| The rename verb follows the rules of the world verbs | D13 |
| An attached client follows a rename | D8 |
| The server moves an older journal file to the current format | D3, D4 |
| A migration checks the old chain first | D4 |
| A migration keeps a copy of the old file | D4 |
| A migration never replaces a copy | D4 |
| The new file takes the place of the journal only when it is complete | D4 |
| The server reports a migration | D4 |
| A journal file of a later format stops the start | D5 |
| Each world of the file has a world key | D1 |
| The journal gives the history of a world a new id | D6 |
| Each event of the file is chained by a hash | D2 |
| The check of a restart reads the journal file | D5 |
| A restore reads a backup of the version 1 | D7 |
| The header of a backup names the journal | D7 |
| An event line holds each field of the event | D7 |
| The repository defines the lines of a backup with a JSON Schema | D7 |
| A restored journal keeps the identity of the backup | D7 |
| A restore refuses a backup that does not check | D7 |
| A span for a migration of the journal | D14 |

## Reuse

- The store operation follows `add_world` and `remove_world` in `crates/mu-server/src/store/worlds.rs`: the reload lock, `blocking`, `world_root` and `delete_made_item`.
- The engine calls follow `WorldEdit::apply` in `crates/mu-server/src/store.rs`.
- The paths come from `crates/mu-core/src/world/new_files.rs`, and the file writes from `crates/mu-server/src/write.rs`.
- The secret item uses the trait `PasswordStore` of `crates/mu-server/src/secrets.rs` as it is.
- The layout keys use `toml_edit`, as `crates/mu-server/src/write.rs` does.
- The migration steps are in `crates/mu-core/src/journal/migrate.rs` (new). They reuse `sync_dir`, `remove_new`, `leftover` and `check` of `crates/mu-core/src/journal/file.rs`.
- The migration library is `rusqlite_migration`, declared in `Cargo.toml` and allowed in `crates/mu-cli/tests/workspace_boundary.rs`.
- The contract tests extend `crates/mu-core/src/journal/contract.rs`.
- The backup lines extend `crates/mu-cli/src/backup_format.rs` and `crates/mu-server/src/backup.rs`. The schema file `crates/mu-cli/schemas/journal-backup-v2.schema.json` (new) follows `crates/mu-cli/schemas/journal-backup-v1.schema.json`.
- The verb follows `remove()` in `crates/mu-cli/src/world.rs`, and the call follows `RemoveWorld` in `crates/mu-proto/proto/mu/v1/portal.proto` and `crates/mu-server/src/service.rs`.
- The tests of the verb are in `crates/mu-cli/tests/world_rename.rs` (new), after `crates/mu-cli/tests/world_edit.rs`.
- The tests of the migration are in `crates/mu-cli/tests/journal_migration.rs` (new), after `crates/mu-cli/tests/journal.rs`.
- The old data are `crates/mu-cli/tests/fixtures/journal-format-1.db.hex` (new), `crates/mu-cli/tests/fixtures/journal-format-1-empty.db.hex` (new) and `crates/mu-cli/tests/fixtures/journal-backup-v1.jsonl` (new).
- The fake `op` of the tests is `crates/mu-server/tests/support/fake_op.py`, and the fake collector is `crates/mu-cli/tests/support/collector.rs`.
- The Renovate hold follows the package rules of `renovate.json`.

## Invariants

- I1: Each hash of a journal file of the format 2 equals the hash that `link` computes from the row before it and its world key. Enforced: crates/mu-core/src/journal/file.rs. Test: a_test_recomputes_the_chain.
- I2: A rename of a world changes no row of `events` and no hash. Enforced: crates/mu-core/src/journal/file.rs. Test: a_rename_changes_no_hash.
- I3: No two rows of `worlds` have the same name. Enforced: crates/mu-core/src/journal/file.rs. Test: an_id_with_events_is_refused.
- I4: A migration changes the journal file only by the last rename, after the new chain passed its check. Enforced: crates/mu-core/src/journal/migrate.rs. Test: a_journal_of_the_format_1_opens, a_directory_that_takes_no_new_file, a_migration_that_fails_on_the_new_file_keeps_the_old_file.
- I5: A migration never replaces and never deletes a file `<file>.format-1`. Enforced: crates/mu-core/src/journal/migrate.rs. Test: a_copy_of_another_journal_stops_the_start.
- I6: A new journal file and a migrated journal file have the same schema. Enforced: crates/mu-core/src/journal/migrate.rs. Test: a_new_file_and_a_migrated_file_have_one_schema.
- I7: A rename writes nothing before each check of D9 passed. Enforced: crates/mu-server/src/store/rename.rs. Test: a_refused_rename_changes_nothing.
- I8: A failed step from S1 to S7 leaves the world `<old>` as it was, or the error names each leftover. Enforced: crates/mu-server/src/store/rename.rs. Test: a_failed_layer_write_undoes_the_rename.
- I9: The journal rename is the last step that can fail with an undo. Enforced: crates/mu-server/src/store/rename.rs. Test: a_journal_that_refuses_the_rename_undoes_the_files.
- I10: A rename never deletes a secret item that the server did not make. Enforced: crates/mu-server/src/store/rename.rs, and the check of the owner in `delete_item` of crates/mu-server/src/secrets.rs. Test: a_keychain_item_of_the_user_stays.
- I11: The span `journal.migration` carries no path and no event text. Enforced: crates/mu-core/src/journal/migrate.rs. Test: span_of_a_migration, which reads the attributes and the events of the span.

## Not covered

- A crash of the server or of the machine between S2 and S9. D12 names the state and the repair, and no code resumes the rename.
- A second process that changes the files of the world during a rename. The reload lock holds only inside one server.
- A file system with no atomic rename, such as some network shares. The journal has the same limit today.
- A journal file with `anchor_seq` above 0. No build writes one yet. The hook keeps the anchor hash as it is, and a unit test covers that path with a file that the test builds.
- An attached client that reads the old history of `<new>` again. The client shows the new world with empty panes until it starts again.
- The time of a migration for a very large journal. The design sets no limit.
- A version 2 backup in an older build. An older build refuses it by its version.
