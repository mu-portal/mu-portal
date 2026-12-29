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

- A change of what the migration of the journal does with its copy.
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

`crates/mu-config/src/format_copy.rs` owns the form of the name. It gets a function that gives the name for a format and a number, and one that lists each copy and each part file beside a file, with its format. D3 uses the same list, so one place knows the form. `mu migrate` prints the path of `copy_path` in the place of a text of its own.

`keep_copy` runs under the lock of D1. It writes the copy to the part file `<file>.format-<n>.part`, with the mode 0600, as today. The names are `<file>.format-<n>`, `<file>.format-<n>.2`, `<file>.format-<n>.3` and so on. Then it takes two steps:

1. It compares the part with each copy of the format `<n>` that exists, also with one after a gap in the numbers. If one has the same data, the part goes, and that copy stays. A copy counts here only if it is private: a regular file of this user with no access for the group and others, and no link to the live file.
2. Otherwise `format_copy::sync_and_rename` puts the part at the first free name. Each thing at a name keeps it, also a thing that mu cannot read.

The same data means the same bytes, but for the schema cookie in the header. `VACUUM INTO` adds one to it (A3). So if a person puts a copy back as the file, the new part differs from that copy only there. The journal has another rule: its copy is a plain copy of the file, and `same_bytes` compares each byte. So the two comparisons stay apart.

The lock of D1 also protects the part file, because each build with this change writes it only under the lock. So its name can stay fixed, and the next copy replaces a part file of a stopped run. If the copy fails, the open fails before the migration, and the error names the path of the first copy, as today.

The alternative is a name with a time. A number shows the order as well, it needs no clock, and the owner chose it.

### D3: The deletion of the copies

`private_file` gets one function that deletes the copies of a file. It takes the path of the file and the `application_id` of its kind. It takes each regular file of the list of D2: the name of the file, `.format-`, a number, and then nothing, `.` with a number, or `.part`. It never follows a link.

- It deletes a part file by its name alone, because a stopped copy can have no header.
- It deletes a copy only if its header has the `application_id`. A file with another header stays.
- If it cannot read or delete a file, it goes on with the others. At the end it gives an error that names each such file, because a second revoke of the same device finds no device and cannot name the rest. A copy that it cannot read counts as one that stays, because it can hold the device.
- If it cannot read the directory, the error names the directory. It never names the live file, because the guide tells a person to delete a file that the error names.

### D4: The revoke and the device file

`Registry::revoke` in `crates/mu-server/src/devices/registry.rs` finds the device, deletes the copies of the device file and of the presence file, removes the device, removes its presence record and ends its connections. An error of the deletion stops none of the later steps. The result of the function tells three cases apart: no device has the name, the device is revoked, and the device is revoked but copies stay. The last one holds the error of the deletion. An open, a search or a removal that fails gives the error of the device file as today, also if a copy stays, because the device is still paired. The removal of the device is one transaction, and it decides if the revoke took place. The two files cannot change in one transaction, so all copies go before it. A stop before the removal leaves a paired device, and the person runs the revoke again. After the removal no second revoke is possible, because no device has the name, so no copy may wait for that time. The deletion in the presence takes no lock, because the revoke holds the lock of the devices, and a report holds the two locks in the other order. The caller can leave while the revoke waits for the connections, so the log also gets a warning that names the copies that stay.

`revoke_device` in `crates/mu-server/src/devices/api.rs` turns only the third case into `failed_precondition` with a text that says that the device is revoked. An error of the device file keeps its text of today. `mu device revoke` prints it and exits with status 1, as for each error of a call.

### D5: The presence file

`Unsaved` in `crates/mu-server/src/presence.rs` gets a mark that a forget or a revoke ran. These two set it, and `Changes` carries it to the write. A row with no value is no such sign: the device can report again before the write, and its row then has a value. A revoke sets the mark also for a device with no record, because an old copy can hold one. A revoke already deleted the copies, as D4 says. The mark makes the write try again and log a copy that stays.

`write` in `crates/mu-server/src/presence/store.rs` deletes the copies if the mark is set. It opens the file first, because that open can move the file and leave a new copy. Then it deletes the copies, runs the transaction in each case, and gives the two results apart. The task that writes has one warning for each of the two, so a copy that stays does not hide a later write that fails, and the reverse. After a deletion that failed, it sets the mark again. So the next write tries again, also if the device came back.

The check at the start removes the record of a device that is no longer paired, and it sets no mark. The owner decided that only a forget or a revoke deletes a copy. The record that such a start finds is of a revoke that stopped after the removal of the device, and that revoke already deleted the copies. It can also be of a device file that is gone, and then the copy can be the only one with the records.

A position that goes with no record deletes no copy. A restore of the journal does this, and it removes no device. A mark alone makes no presence file.

If the server cannot use the presence file, it changes nothing in it, and it leaves the copies. One of them can be the only good file. A removal then writes one warning that names the presence file and says that the file and its copies can still hold the device.

`open_with` logs that the file moved. Today it reads the old format before the open. An open that waited for the lock of D1 would then log a move that another one made. So the line depends on the hook `to_ids`, which runs only in the open that moves the file.

### D6: What enforces the rules, and the telemetry

Tests enforce each requirement; `tasks.md` names them. Review alone covers the text of the two pages. The change adds no entry point, no exit point and no seam, so it adds no span and no metric. `RevokeDevice` and `ForgetDevices` have their spans, and a failed revoke marks its span as today. No format of stored data changes, so the change has no migration. The build of the format 2 reads each copy name only to compare it or to delete it.

## Requirement map

| Requirement | Decision |
|---|---|
| The server copies a presence file before it moves it | D1, D2 |
| One open at a time moves a presence file | D1 |
| A removed record leaves no copy | D3, D5 |
| A revoke that stops early can run again | D4 |
| A start keeps the copies of the presence file | D5 |
| A presence file that the server cannot use keeps its copies | D5 |
| A revoke leaves no copy of the device file | D3, D4 |
| mu device revoke removes a device | D4 |

## Reuse

- The lock: `connect` in `crates/mu-identity/src/private_file.rs`, with the lock of SQLite that `rusqlite` gives. No new dependency.
- The name, the part file and the rename: `crates/mu-config/src/format_copy.rs`, which also gets the list of the copies.
- The header of a copy: `crates/mu-config/src/sqlite.rs`.
- The retry and the one warning: `Presence::save` in `crates/mu-server/src/presence.rs`.
- The file of the format 1 for the tests: `crates/mu-server/tests/data/presence-format-1.db`.

## Invariants

- I1: Only one connection at a time runs the copy and the migration of a private file. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `four_opens_make_one_copy`.
- I2: No step replaces a file at the name of a copy. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `another_copy_gets_the_next_name`.
- I3: No migration runs before a whole copy of the file is in its place. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `a_copy_that_fails_stops_the_move`.
- I4: The deletion takes only a file with the exact name of a copy and the kind of the file, or a part file. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `only_a_copy_of_the_kind_is_deleted`.
- I5: A copy that stays never stops a revoke. Enforced: `crates/mu-server/src/devices/registry.rs`. Test: `a_revoke_with_a_copy_that_stays`.
- I6: Only a forget or a revoke deletes a copy of the presence file. Enforced: `crates/mu-server/src/presence.rs`. Test: `a_write_with_no_removed_record_keeps_the_copies` and `a_start_that_removes_a_record_keeps_the_copies`.
- I7: A deletion that failed runs again at the next write. Enforced: `crates/mu-server/src/presence.rs`. Test: `a_deletion_runs_again_after_a_new_report`.
- I8: A revoke that failed never says that the device is revoked. Enforced: `crates/mu-server/src/devices/api.rs`. Test: `a_failed_revoke_does_not_say_revoked`.
- I9: No device goes from the device file before the server tried to delete each copy that can hold it. Enforced: `crates/mu-server/src/devices/registry.rs`. Test: `a_revoke_that_fails_can_run_again`.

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
- A copy that stays after a restart of the server. The warning named it, and the next forget or revoke tries again.
- A build from before this change that opens the same old file at the same moment. It knows no lock, so it can still replace the part file or the copy. Today only the presence file has an older format, and the lock of the journal keeps a second server away from it.
- An open that waits while a later build moves the file. The second read of `user_version` refuses it, but no test can stop an open at that point.
- The journal. It has a lock and rules of its own.
