---
verdict: approve
phase: plan
reviewed_at: 2026-12-29T18:38:13+00:00
head: 55e5125fb9f48b35b6d206ade3a56377d71ccf8e
round: 2
next_id: 9
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| After a restore of the journal, the id of a world in the server does not disagree with the journal. | goal | A restore says that the journal cannot store an id |
| A restore needs a server that runs with `--wait-for-restore` and still waits. mu refuses any other restore, and a second one, with an error that names the flag. | goal | A restore needs a server that waits for it |
| One guard holds from the start of a restore to the release of the worlds, and a second restore is refused. | goal | One restore runs at a time |
| A report of a device does not store a read position under an id of before the swap. | goal | A report during a restore uses the ids of the restored journal |
| If the journal cannot store the id of a world after the restore, the command stops with an error that names the world and says to start the server again, and no world connects. | goal | A restore says that the journal cannot store an id |
| The two older log lines of `world_ids.rs` name the cause of the journal error. | goal | none |
| A restore needs a server that runs with `--wait-for-restore` and still waits. Each other server refuses it. A restore after the server released its worlds is refused too. | what-changes | A restore needs a server that waits for it |
| One restore runs at a time, from its start until the server releases its worlds. The server refuses a second one. | what-changes | One restore runs at a time |
| If the journal cannot store the id of a world after the swap, the restore ends with an error that names the world, and no world connects. | what-changes | A restore says that the journal cannot store an id |
| A report of a device that arrives during the swap waits until the server has the new ids. | what-changes | A report during a restore uses the ids of the restored journal |
| Two log lines about the id of a world name the cause of the journal error. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 20b7e224acb8f059bd56ce6e1f1108ee3b0cd8c4 | 7ba9426d2cd769bda3ac522b57dc669ad81543b948e4699e165d935cb22b185a | 5dc4592cc2f7 | changes-requested | 8 | 0 | 0 | 0 |  |
| 2 | plan | check | 55e5125fb9f48b35b6d206ade3a56377d71ccf8e | 0c29c27aa5c32eae28bcaeaa6a119e3570460fe71bfd9ad722705c1e20eec89d | 713b8cf896e9 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore needs a server that waits for it"],"This SHALL hold for a server that started without the flag, and for one that released its worlds after a restore."] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.63 | pap-1: The requirement wants an error that names the flag from each server that does not wait. D2 checks the journal first, so a server with events, also after a normal restore, answers that the journal holds events and names no flag.; ped-1: The requirement gives a server that released its worlds after a restore the error that names the flag. After a restore of a backup with events, the plan gives `the journal holds events` instead, because D2 runs the events check first. The same holds for a server with no flag whose journal holds events or is in memory. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: One restore runs at a time"],"the server SHALL refuse each other restore with the code `aborted` and an error that says that another restore runs"] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.65 | pap-2: The requirement wants `aborted` for each other restore until the release. After the swap of a backup with events, the events check of the journal comes before the turn, so a second restore gets `failed_precondition` and `the journal holds events`.; ped-2: The requirement gives `aborted` to each other restore until the release. Between the swap of a backup with events and the release, D2 gives the second caller `failed_precondition` with `the journal holds events`. The scenario for this time uses only a backup with no event, so it does not show the difference. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The two older log lines of `world_ids.rs` name the cause of the journal error."] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.69 | The goal and the proposal ask that two log lines name the cause of the journal error. Only D4 and task 2.1 mention them: no requirement states it, and no read check covers it, although D6 leaves it to review. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"With events in the journal, `mu server restart` starts a server that does not wait."] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | After an id that failed, `mu server restart` starts a server whose worlds stay disconnected. The held server records each world as down. The new server finds events, so it does not wait and applies that record, which turns each autoconnect off. Until now a held server had an empty journal, so the record was skipped. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The reports wait during the swap"],"A restore takes it for writing just before `finish`, and keeps it until the presence followed the new journal."] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | No task tests I5 when the caller of the restore leaves after the swap. D5 says how long the restore keeps the write lock, but not that the lock moves into the task after the swap. A guard that the call keeps drops with the call, and a report then runs with the old ids. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore says that the journal cannot store an id"],"Its error SHALL name each such world and say that the restored journal is in place"] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | The error must name each world that failed, and no scenario or task has two of them. The refresh reads the cells from a hash map, so an error that names only the first world, or gives the names in a random order, passes each planned test. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: A failed id keeps the worlds"],"lets the presence follow the journal, does not release, and gives the error of D3"] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  |  | After an id that failed, the list still gives that world its old id. A report with the new journal id, that old id and a position up to the last event stores the position under an id of before the swap. The goal says that no report does this. A client that read no event of the world sends no such position. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Scenario: A second restore after a backup with no event"],"stderr names `--wait-for-restore`, the exit status is 1, and the journal holds no event"] | fixed | f9315ab60ef5d39839ef329c6d77e2c4fa648487 | 1 |  | severity? should-fix 0.60 | The release runs in a task of its own while the answer goes out. A second restore directly after the answer can still find the state `Restoring` and get `another restore of the journal runs`, where the scenario asks for the flag. The time is very short. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/restore-guard/.openspec.yaml | 0b814123e44142882882ee26d9d5d2e6d2572472 |  |
| openspec/changes/restore-guard/clarify.md | cfdae4dd3af4e65fd624be6cc363d8c5ddc1c900 |  |
| openspec/changes/restore-guard/design.md | 7ac0e8db6d8a457fb18a03d8c36e40ef0c479a74 |  |
| openspec/changes/restore-guard/explore.md | 1ef317f8189242f135d6af3a2a983c8023f96b8b |  |
| openspec/changes/restore-guard/proposal.md | 9d8c720eda63855371a0d9075e482337e8d11d02 |  |
| openspec/changes/restore-guard/specs/device-presence/spec.md | 36dfc52ecada3b3c2ad0277c125fec03275df6f0 |  |
| openspec/changes/restore-guard/specs/journal-backup/spec.md | e39413571089c162a791e64d1f70bc81afe6f8a4 |  |
| openspec/changes/restore-guard/tasks.md | sha256:7f47284dcf531d3a6cda34afff2b10a8d57e1a8d09308b6952f9987821c26758 |  |
