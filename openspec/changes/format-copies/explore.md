---
name: format-copies
mode: short
status: adopted
recall: done
---
# Exploration: format-copies

## Problem

Question: How does mu keep a good copy of a private file before a migration when two processes open the file at one time, what happens to an older copy, and how long does a copy stay?

Why: `private_file` reads the format, looks for the copy and writes it with no lock, so a second process can put a copy of the migrated file over the good one. A copy from an earlier run is accepted by its header alone, so newer data can get no copy. A copy keeps each device that a later revoke or forget removes, and a person can put it back. Issue #967 tracks the work.

If nothing is done: The device file gets its format 2 with #906. Then two processes can lose the only copy of the keys, and a copy that somebody puts back pairs a revoked device again.

- K1: A change of a stored format ships a migration through `rusqlite_migration`, with a copy of the file first. No downgrade. (engram emdksk4pxe, contributing/stored-data.md)
- K2: Only `mu device forget` or a revoke removes a presence record. (Sean, 2026-12-23, engram 2xweg14rp0)
- K3: The format of no file changes in this change. The copy of the journal keeps its rules. (issue #967)
- K4: The change `key-arguments` is merged, so this change can edit `crates/mu-config/src/format_copy.rs`. (Sean, 2026-12-29)

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | One SQLite connection can hold the lock of the file over the read of the format, the copy and the migration. | The copy needs a lock file of its own. | tested | The page https://sqlite.org/pragma.html says that the mode EXCLUSIVE never releases a lock before the mode NORMAL and the next access. A probe held the lock over `VACUUM INTO` and a migration, and a second connection got "database is locked" until then. | none: the design states it |
| A2 | Processes that wait for this lock do not block each other. | Two openers wait for each other until the busy time ends. | tested | A probe with four openers in 60 rounds had no error, and one opener did the move, when `BEGIN EXCLUSIVE` came before the pragma. With the pragma first, 17 openers in 12 rounds failed, because each one kept a shared lock. | none: the design states it |
| A3 | `VACUUM INTO` writes the same bytes for the same data, but for the schema cookie, to which it adds one. | An interrupted migration leaves a second copy of the same data. That costs only space. | tested | A probe compared the copies of one file, also after a row was added and removed. The review of the code found the schema cookie, with a copy of a copy. | none: the design states it |
| A4 | The migration library does not protect a second process. | The lock can end before the migration. | tested | `goto` of `rusqlite_migration` 2.9.0 reads `user_version` before its transaction starts, so the second process runs the same migration again. | none: the design states it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What happens to an older copy with other data? | It stays. The new copy gets the next free name: `.format-1`, then `.format-1.2`, `.format-1.3`. | operator | no | yes | yes |
| C2 | How long does a copy stay? | With no time limit, until a forget or a revoke. These delete the copies of each file that they change. | operator | no | yes | yes |
| C3 | What happens if a copy with the same data exists? | mu keeps it and makes no second one. | agent | no | no | yes |
| C4 | What happens if another thing is at the name of the copy, such as a directory or a file of another kind? | mu leaves it alone and takes the next free name, as in C1. Before, the server did not move the file. | agent | no | yes | yes |
| C5 | Which files does a revoke or a forget delete? | Each file with the exact name form of a copy and the `application_id` of the file, and each part file of a stopped run. Another thing at such a name stays. | agent | no | yes | yes |
| C6 | What happens if a copy cannot be deleted at a revoke? | The revoke still takes effect and ends the connections. The command then fails with an error that says so and names the copy. | agent | no | yes | yes |
| C7 | What happens if a copy of the presence file cannot be deleted? | The record goes. The log gets the one warning of a failed write, which names the copy, and the server tries again at the next change. | agent | no | yes | yes |
| C8 | What locks the file? | SQLite itself, on the connection that migrates. There is no lock file. | agent | no | no | yes |
| C9 | What does the change leave out? | The copies of the journal, a verb that lists or deletes copies, and `mu leave`, which deletes no copy: the pairing file has one format, and the server still knows the device. | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | The file name of a second copy is new |
| adds | yes | The exclusive locking mode of SQLite is a new pattern in the repository |
| hard | no | A copy is only for a person, no build reads it back, and a later build can delete both name forms |
| visible | yes | The names of the copies, and the result of a revoke and a forget |
| breaks | yes | A revoke and a forget delete files that stayed before, and two rules of the presence file change |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The path of a copy, `<file>.format-<n>` or `<file>.format-<n>.<k>` | A copy with a name that a person chose is no copy for mu, so a revoke does not delete it. | The person moves the copy with its file, or it stays at the old place. mu looks only beside the file. | A copy of a copy has another name, so it stays. | not supported: mu joins no files. | A second migration from the format `<n>` keeps the first copy, and takes the next free name for other data. |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | One lock over a copy and a migration of a SQLite file | adopt | PRAGMA locking_mode exclusive lock held after transaction, VACUUM INTO consistent copy | https://sqlite.org/pragma.html https://sqlite.org/lang_vacuum.html | SQLite is a dependency already, its lock ends with the process, and the wait keeps the busy time of the file |

## Walkthrough

1. A person installs a build with a new format of the presence file and starts the server. The directory of the journal then holds `journal.db.presence` and `journal.db.presence.format-1`.
2. They put the old build and the old file back, play for a week, and install the new build again. The directory now also holds `journal.db.presence.format-1.2` with the data of that week. The first copy is as it was.
3. They sell the laptop and run `mu device revoke laptop`. It prints `laptop: revoked`. No file `journal.db.devices.format-*` and no file `journal.db.presence.format-*` that mu made is there any more.
4. On another day a copy of the device file cannot be deleted. `mu device revoke tablet` ends with the status 1 and says that the device is revoked, and that the copy stays, with its path. The person deletes the file.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A revoke deletes a file that mu did not make. | designed-out | C5: the exact name, a regular file, and the `application_id` |
| R2 | A forget soon after an update deletes the only way back to the old data. | accepted | The owner took the option "Until forget/revoke" on 2026-12-28 |
| R3 | A start that drops the record of a device that is no longer paired deletes the copy that the same start made. | designed-out | The owner on 2026-12-29: a revoke that stops early must run again, and nothing else deletes a copy. The revoke deletes the copies before it removes the device, and a start leaves them |
| R4 | A process with the lock hangs, and each other open fails. | designed-out | The busy time of the file limits the wait, and the lock ends with the process |
| R5 | A build from before this change opens the same old file at the same moment, and replaces the copy. | designed-out | Only the presence file has an older format today, and the lock of the journal keeps a second server away from it |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A4, N1, C1 to C9 | O1 |
| old-data | N1, C3, `crates/mu-identity/src/private_file.rs` | none |
| evidence | A1 to A4 and the answers of the owner on 2026-12-28 | none |
| cells | The columns hard and notice of C1 to C9 | none |
| undecided | The walkthrough and R1 to R5 | O2 |
| unasked | C1 to C9 against issue #967 | none |
| prior-art | P1 and its two pages | none |
| contradiction | K1 to K4 against C1 to C9 | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C3 | A hard link to the live file has the same bytes as the copy, and the migration then changes both. | fixed | A link to the live file never counts as a copy, as the code checks today. The new copy takes the next free name | yes |
| O2 | C6 | A revoke that deletes the device first and stops before the copies leaves a copy for good. | fixed | The copies go first, and then the device. After a stop between the two, the person runs the revoke again | yes |

## Not yet specified

None.
