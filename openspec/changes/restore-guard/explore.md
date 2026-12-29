---
name: restore-guard
mode: short
status: adopted
recall: done
---
# Exploration: restore-guard

## Problem

Question: How does a restore of the journal end with one id for each world, in the server and in the journal, also when a step after the swap fails, a second restore comes, or a device reports at that moment?

Why: After the swap of the journal file, the server reads the id of each world again and then connects the worlds. Three things can come between: the journal refuses an id, a second restore starts, or a report of a device arrives. Then the API, the scripts and the telemetry use another id than the journal, or a read position is lost. Issue #969 tracks the work. It comes from points 6 and 8 of #954.

If nothing is done: The cases stay rare, but nothing shows them to the user. A wrong id stays until the next start.

- K1: A restore needs a server that runs with `--wait-for-restore` and still waits. A server that started normally with an empty journal needs a restart. (Sean, 2026-12-28)
- K2: A restore refuses a journal that holds events, and says so. (spec journal-backup)
- K3: No format of stored data changes, and no message of the API changes.
- K4: The ids and names of `docs/src/content/docs/decisions/ids-and-names.md` stay as they are.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | After a restore, the journal can refuse the id only of a loaded world that the backup does not hold. | The error can also name a world of the backup. It is still true, so nothing breaks. | tested | `world_id` in `crates/mu-core/src/journal/file.rs` gives the id of a known name from memory, and only a new name writes a row. | none: the code shows it |
| A2 | No world records an event while the server waits. | A second restore could meet new events. The events check of the journal then refuses it. | tested | `is_held` in `crates/mu-core/src/session.rs` refuses each connect and keeps the notes until the release. `crates/mu-core/tests/restore_hold.rs` tests it. | none: the spec states it |
| A3 | A client gets the new journal id before the server has the new ids. | The window does not lose a position, and the lock of the reports changes nothing for the user. | tested | The swap ends each stream, a new stream reads the journal id from the journal, and the refresh of the ids runs in a later task. `take` in `crates/mu-server/src/presence.rs` accepts a report with the new journal id at once. | none: the code shows it |
| A4 | The answer of a session to a new id never waits for a report of a device. | The restore and the report wait for each other. | tested | A session has no access to the presence. `crates/mu-core` does not depend on `mu-server`. | none: the workspace rules state it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which server takes a restore? | Only one that waits for it. Each other server refuses with an error that names the flag. | operator | no | yes | yes |
| C2 | What happens if the journal refuses the id of a world after the swap? | The restore ends with an error that names the world and says to start the server again. No world connects until then. | operator | no | yes | yes |
| C3 | What happens to a second restore while one runs? | The server refuses it with "another restore of the journal runs", from the start of the first one until the server starts to connect its worlds. | agent | no | yes | yes |
| C4 | Which error comes first? | The header of the backup, then a journal in memory or with events, then a second restore, then a server that does not wait. | agent | no | yes | yes |
| C5 | What happens to a report of a device during the swap? | It waits until the server has the new ids and the presence follows the new journal. | agent | no | no | yes |
| C6 | What happens after a restore that fails before the swap? | The server waits again and takes another restore, as today. | agent | no | yes | yes |
| C7 | What does the change leave out? | A restore into a server that connects its worlds, a retry in the background, and an undo of the swap. | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | No name, key or format of a file changes |
| adds | no | The hold of the portal exists, and `tokio` is a dependency already |
| hard | no | Each rule is a check in the code, and a later build can drop it |
| visible | yes | Two refusals and one error of `mu journal restore` |
| breaks | yes | A server that started normally with an empty journal took a restore before |

## Walkthrough

1. A person starts the server with `mu server` on a new machine, and runs `mu journal restore ~/b.jsonl`. The command prints `mu journal: /home/aria/b.jsonl: the server does not wait for a restore: start it with mu server --wait-for-restore` and exits with status 1. Nothing changed.
2. They stop the server and start it with `--wait-for-restore`. The restore prints `/home/aria/b.jsonl: 1342 events restored to the journal 01KCA6WZ4S8N7Q5Y3B2X1V0T9R`, and the worlds connect.
3. They run the restore again by mistake. The command says that the journal holds events.
4. On another day the disk is full directly after the swap, and the list holds `alpha/bryn`, which the backup does not hold. The command says that the restored journal is in place, that it cannot store the id of `alpha/bryn`, and that they start the server again. They free some space and run `mu server restart`. The new server finds events in the journal, does not wait, and connects the worlds.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A person with a script that restores into a normally started server gets an error. | accepted | Sean on 2026-12-28 took "Only a waiting server" with this cost. The guide already tells people to use the flag |
| R2 | The caller of a restore goes away, and the server stays blocked for each later restore. | designed-out | The turn of a restore ends when its value drops. After the swap, a task of its own does the last steps, as today |
| R3 | A report waits long, because the server checks a large backup file before the swap. | accepted | The wait starts at the end of the upload, and it lasts as long as the check. The report then counts, and nothing is lost |
| R4 | A failed id leaves a waiting server with a restored journal. | designed-out | C2: the error says what to do, and a restart with events in the journal does not wait, as the spec states today |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A4, C1 to C7 | none |
| old-data | K3, C2, the restart rule of the spec journal-backup | O1 |
| evidence | A1 to A4 and the two answers of the operator | none |
| cells | The columns hard and notice of C1 to C7 | none |
| undecided | The walkthrough and R1 to R4 | O2 |
| unasked | C1 to C7 against issue #969 | none |
| prior-art | No search ran, because the change adds nothing | none |
| contradiction | K1 to K4 against C1 to C7, and C2 against the ask 1 of #969 | O3 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C2 | A backup with zero events leaves the journal empty, so after a failed id the restarted server waits again and its worlds do not connect. | accepted | The restarted server keeps the flag, as the spec states for each empty journal. The person restores again, or starts the server without the flag | yes |
| O2 | C3 | If the server ends the turn only after each world connected, a slow game keeps the text "another restore of the journal runs" for a long time. | fixed | The turn ends when the server stops to wait, before the first connect. A later restore gets the text of C1 or of K2 | yes |
| O3 | C2 | The issue asks for a new try at the next event. C2 does not do that. | refuted | The operator chose the error on 2026-12-29, with both options shown | yes |

## Not yet specified

None.
