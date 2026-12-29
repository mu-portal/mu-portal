# Design

## Context

See `proposal.md` for the reason. `explore.md` holds the choices C1 to C9 and the tests of the assumptions A1 to A4.

- `connect` in `crates/mu-identity/src/private_file.rs` opens each private file: the presence file, the device file and the pairing file. It reads the format, calls `keep_copy`, and then runs `rusqlite_migration`. Each step takes and frees the lock of SQLite on its own.
- `rusqlite_migration` reads `user_version` before it starts its transaction. So a second process that read the old format runs the same migration again, and a migration such as `ALTER TABLE` then fails.
- `crates/mu-config/src/format_copy.rs` holds the name of a copy and the step that syncs and renames it. The journal uses it too.
- The server writes the presence file in a task, up to one second after a change. A removed record is a row with no value in `Changes`. If a write fails, the task logs one warning, keeps the changes, and writes them again with the next change.
- Only the presence file has a second format today.

## Goals / Non-Goals

**Goals:**

- One lock for the read of the format, the copy and the migration.
- No step that replaces or deletes a file that mu did not write.
- Rules that hold for the device file with no new code when it gets a second format.

**Non-Goals:**

- A change of `crates/mu-config` or of the copy of the journal.
- A lock against a person who moves files while a server starts.

## Decisions

### D1: SQLite holds the lock

`connect` reads `user_version` after the check of the file. If the format is older than the one of this build, also in a new file, it takes the lock in this order on its one connection:

1. `BEGIN EXCLUSIVE`, which waits up to the busy time of the file
2. `PRAGMA main.locking_mode = EXCLUSIVE`
3. `COMMIT`, after which the connection keeps the lock

Then it reads `user_version` again, keeps the copy, and runs the migrations. At the end, it sets the mode to `NORMAL` and reads the file one time, which frees the lock. On an error the connection closes, and this frees the lock too. A process that ends frees it as well.

The second read of `user_version` decides. If another process moved the file, nothing is left to do. If a later build moved it past the format of this build, the open fails as for each file of a later format.

The order of the three steps matters. If the mode comes first, each waiting connection keeps a shared lock, and all of them fail at the end of the busy time. A trial with four connections showed both cases (A2).

The alternatives:

- A lock file beside each private file, or a lock on the directory. Both need a wait loop of our own, and a build with no such lock can still write the file between the copy and the migration.
- Only a check of the header of the part file and a step that replaces nothing, as the issue proposes. It protects the copy, but the second process still runs the migration again.

### D2: The name of the copy

`keep_copy` runs under the lock of D1. It writes the copy to the part file `<file>.format-<n>.part`, with the mode 0600, as today. Then it looks at the names `<file>.format-<n>`, `<file>.format-<n>.2`, `<file>.format-<n>.3` in this order:

- If a name is free, `format_copy::sync_and_rename` puts the part there.
- If the name holds a regular file with the same bytes as the part, which is not a link to the live file, the part goes, and the copy that exists stays.
- Each other thing keeps the name, and the search goes on. This includes a thing that mu cannot read.

SQLite writes the same bytes for the same data (A3). If it did not, the result would be one more copy, and no lost data.

The lock of D1 also protects the part file, because each build with this change writes it only under the lock. So its name can stay fixed, and the next copy replaces a part file of a stopped run. If the copy fails, the open fails before the migration, and the error names the path of the first copy, as today.

The alternative is a name with a time. A number shows the order as well, it needs no clock, and the owner chose it.

### D3: The deletion of the copies

`private_file` gets one function that deletes the copies of a file. It takes the path of the file and the `application_id` of its kind. It reads the directory and takes each regular file whose name is the name of the file, `.format-`, a number, and then nothing, `.` with a number, or `.part`. It never follows a link.

- It deletes a part file by its name alone, because a stopped copy can have no header.
- It deletes a copy only if its header has the `application_id`. A file with another header stays.
- If it cannot read or delete a file, it goes on with the others. At the end it gives an error that names the first such file. A copy that it cannot read counts as one that stays, because it can hold the device.

### D4: The revoke and the device file

`Registry::revoke` in `crates/mu-server/src/devices/registry.rs` finds the device, deletes the copies, removes the device, removes its presence record and ends its connections. An error of the deletion stops none of the later steps, and the function gives it at the end. The copies go first, so a stop of the server in between leaves a paired device, and the person runs the revoke again.

`revoke_device` in `crates/mu-server/src/devices/api.rs` turns the error into `failed_precondition`, with a text that says that the device is revoked. `mu device revoke` prints it and exits with status 1, as for each error of a call.

### D5: The presence file

`PresenceFile::write` in `crates/mu-server/src/presence/store.rs` deletes the copies if a record of `Changes` has no value. It does so before the transaction, runs the transaction in each case, and then gives the error of the deletion. The task that writes needs no change: it warns one time, puts the changes back, and the next write tries again. So a forget, a revoke and the check at the start follow one rule.

A position that goes with no record deletes no copy. A restore of the journal does this, and it removes no device.

### D6: What enforces the rules, and the telemetry

Tests enforce each requirement; `tasks.md` names them. Review alone covers the text of the two pages. The change adds no entry point, no exit point and no seam, so it adds no span and no metric. `RevokeDevice` and `ForgetDevices` have their spans, and a failed revoke marks its span as today. No format of stored data changes, so the change has no migration. The build of the format 2 reads each copy name only to compare it or to delete it.

## Requirement map

| Requirement | Decision |
|---|---|
| The server copies a presence file before it moves it | D1, D2 |
| One open at a time moves a presence file | D1 |
| A removed record leaves no copy | D3, D5 |
| A revoke leaves no copy of the device file | D3, D4 |

## Reuse

- The lock: `connect` in `crates/mu-identity/src/private_file.rs`, with the lock of SQLite that `rusqlite` gives. No new dependency.
- The name, the part file and the rename: `crates/mu-config/src/format_copy.rs`, with no change.
- The header of a copy: `crates/mu-config/src/sqlite.rs`.
- The retry and the one warning: `Presence::save` in `crates/mu-server/src/presence.rs`.
- The file of the format 1 for the tests: `crates/mu-server/tests/data/presence-format-1.db`.

## Invariants

- I1: Only one connection at a time runs the copy and the migration of a private file. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `four_opens_make_one_copy`.
- I2: No step replaces a file at the name of a copy. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `another_copy_gets_the_next_name`.
- I3: No migration runs before a whole copy of the file is in its place. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `a_copy_that_fails_stops_the_move`.
- I4: The deletion takes only a file with the exact name of a copy and the kind of the file, or a part file. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `only_a_copy_of_the_kind_is_deleted`.
- I5: A copy that stays never stops a revoke. Enforced: `crates/mu-server/src/devices/registry.rs`. Test: `a_revoke_with_a_copy_that_stays`.

## Risks / Trade-offs

- [A hung process holds the lock] → Each other open fails after the busy time of the file, 5 seconds at a start, with the error of SQLite. The lock goes with the process.
- [A forget soon after an update removes the way back] → The owner accepted it. The guide says it.
- [Many copies after many changes between two builds] → Each one holds different data, and each one goes at the next forget or revoke.
- [A backup tool makes a hard link of a copy] → The deletion removes the name beside the file only.

## Migration Plan

None. A copy of an earlier build has the first name, so a revoke or a forget deletes it too.

## Not covered

- A copy that a person moved or gave another name, and a backup of the disk. mu does not know them.
- A person who puts a file at the free name between the look and the rename. The window is one system call, and mu names the file.
- A deletion that fails at the last write before the stop of the server. The warning names the copy, and the next forget or revoke tries again.
- A stop of the server between the deletion of the copies and the removal of the record. The record stays, and the person runs the command again.
- A file in WAL mode. No private file uses it.
- The journal. It has a lock and rules of its own.
