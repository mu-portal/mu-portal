---
verdict: approve
phase: plan
reviewed_at: 2026-12-15T15:30:53+00:00
head: 61c20627c4d9d670f44ec4e038ecc64207c0752b
round: 2
next_id: 20
lenses:
  spec-lint: ok
  plan-approach: partial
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
| mu world rename <old> <new> | goal | mu world rename gives a world a new id; The rename verb follows the rules of the world verbs; A rename refuses a world that is not disconnected; A rename refuses a world that it cannot move; A rename refuses an id that it cannot take; A rename refuses an id that the journal knows; A rename refuses a server that cannot do it; A failed step undoes the steps before it; A rename that the server cannot finish exits with status 1; A rename applies only its own world; An attached client follows a rename; A rename gives the layout entries the new key; A rename into a game that exists keeps the connection |
| The world keeps its scripts | goal | A rename moves the scripts of the character; A rename into a new game copies the game |
| The world keeps its stored password | goal | A rename moves the item that the server made; A rename keeps a reference that the server did not make |
| The world keeps its stored history | goal | A rename keeps the history of the world; The journal gives the history of a world a new id; Each world of the file has a world key; The server moves an older journal file to the current format |
| A new verb, `mu world rename <old> <new>`, and a new API call, `RenameWorld`. | what-changes | mu world rename gives a world a new id; The rename verb follows the rules of the world verbs; A rename refuses a world that is not disconnected; A rename refuses a world that it cannot move; A rename refuses an id that it cannot take; A rename refuses an id that the journal knows; A rename refuses a server that cannot do it; A failed step undoes the steps before it; A rename that the server cannot finish exits with status 1; A rename applies only its own world; An attached client follows a rename |
| The server moves the character file and the scripts of the character. | what-changes | mu world rename gives a world a new id; A rename moves the scripts of the character |
| The server moves the secret item that it made for the world. | what-changes | A rename moves the item that the server made; A rename keeps a reference that the server did not make |
| The server gives the entry of the world in each `[world-layouts]` table its new key. | what-changes | A rename gives the layout entries the new key |
| The server gives the history of the world in the journal its new id. | what-changes | A rename keeps the history of the world; The journal gives the history of a world a new id |
| `<new>` is any valid world id. If its game part has no game file, the new game gets a copy of the old game file. It also gets a copy of the directory `scripts/games/<old game>/`. | what-changes | A rename into a new game copies the game; A rename into a game that exists keeps the connection |
| The journal file gets the format 2. A new table `worlds` maps a world key, a ULID, to the current id of the world. | what-changes | Each world of the file has a world key |
| Each event stores the key, and the hash chain covers the key. A rename then changes one row of `worlds` and no event. | what-changes | Each event of the file is chained by a hash; Each world of the file has a world key; The journal gives the history of a world a new id |
| **BREAKING** At the open of a journal file of the format 1, a build with this change moves the file to the format 2. An older build does not open the new file. | what-changes | The server moves an older journal file to the current format; The check of a restart reads the journal file; A journal file of a later format stops the start |
| **BREAKING** Each hash of the chain changes, and the genesis text becomes `mu-journal-v2`. The journal id, the sequence numbers, the event ids and the origins stay. | what-changes | Each event of the file is chained by a hash; The server moves an older journal file to the current format |
| The migration runs through the crate `rusqlite_migration`. It checks the old chain first, and it writes the new file beside the old one. Then it checks the new chain and keeps a copy of the old file as `<file>.format-1`. Last, it puts the new file in place. | what-changes | A migration checks the old chain first; A migration keeps a copy of the old file; A migration never replaces a copy; The new file takes the place of the journal only when it is complete; The server reports a migration; A span for a migration of the journal |
| A backup gets the version 2, with the world key of each event. `mu journal restore` reads the versions 1 and 2. | what-changes | The header of a backup names the journal; An event line holds each field of the event; The repository defines the lines of a backup with a JSON Schema; A restored journal keeps the identity of the backup; A restore refuses a backup that does not check; A restore reads a backup of the version 1 |
| A restore of a version 1 backup checks the old chain and then computes the new one. | what-changes | A restore reads a backup of the version 1; A restored journal keeps the identity of the backup |
| `rusqlite` goes back from 0.44 to 0.43, because `rusqlite_migration` 2.9.0 needs `rusqlite` 0.43. A Renovate rule holds it there. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-19 | should-fix | accepted | The owner accepted the two gaps on 2026-12-15. The author checked both facts in the session: the rusqlite limits of refinery and rusqlite_migration on crates.io and in the library repository, and the history of the pin with git show fbf5ed88. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 684714fe1eb9d7c142cd5681c4698339fa5114a9 | 697eb8c7b155d40bca5c5cc3097ad9fda548f567d2ddc766c2ed12955638756c | 9874add138da | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 61c20627c4d9d670f44ec4e038ecc64207c0752b | aff5f67de0f22239251c26926a7f35f048a488f98d76f05917f4162084c09975 | 1dd4fb0a101d | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: An event line holds each field of the event"],"`world` SHALL be the id that the world has at the start of the backup."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | No decision makes the world of a backup line the id at the start of the backup. D7 reads the current name with each page, and the backup reads its pages lazily, so a rename during a backup gives one key two names, and the restore of that backup refuses it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename refuses a server that cannot do it"],"WHILE the server waits for a restore, a `RenameWorld` call SHALL fail with `failed_precondition`."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | D9 puts the refusal of a server that waits for a restore in the store, and a store refusal maps to invalid_argument. No decision gives the failed_precondition status that the requirement names. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`rusqlite` goes back from 0.44 to 0.43, because `rusqlite_migration` 2.9.0 needs `rusqlite` 0.43. A Renovate rule holds it there."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? suggestion 0.63 | The item of What Changes for the rusqlite pin and the Renovate rule has no requirement. D3 and task 1.1 build it, but the intent map has no requirement to name for it. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The journal gives the history of a world a new id"],"IF the journal holds an event under the id `<new>`, THEN the rename SHALL fail and change nothing."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? blocker 0.71 | The journal rename of an old id with no event into a new id that holds events has no test. FileJournal updates zero rows of `worlds` there, so UNIQUE never fires and the no-event success path lets the rename through, while MemoryJournal refuses it. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-cli/src/backup_format.rs",279] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | The unit test `a_later_version_is_refused` asserts that version 2 is refused. Version 2 becomes the written and read version, and task 4.2 moves only the integration test `a_later_version_names_line_1` to 3. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/event-journal/spec.md","Requirement: Each world of the file has a world key"],"The key of a world SHALL never change."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | No test appends under the new id after a rename. If the name map of `Inner` keeps the old name, the next append for <new> makes a second row with the same name and fails on UNIQUE, or forks the key. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: A migration changes the journal file only by the last rename, after the new chain passed its check."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | The I4 test cannot fail for a migration that writes in place. In a directory of mode 0500, step 1 cannot open the WAL-mode file, so the run ends before steps 5 to 8. A probe of a WAL file in a 0500 directory failed with `attempt to write a readonly database`. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: A migration writes beside the journal file and swaps last"],"Close the old file with a checkpoint, so the file holds each page and no `-wal` file stays."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | The migration is never tested on a format 1 file with a non-empty `-wal`, which is the state after the old build stopped without a clean close. Step 2 exists for that case, but each fixture of task 3.1 comes from a clean stop, so a lost checkpoint before the copy of step 5 is never exercised. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename into a game that exists keeps the connection"],"IF the renamed world gets another host, another port or another TLS value from that game, THEN the rename SHALL fail and change nothing."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | Check 7 compares the host, the port and the TLS value, but task 5.3 tests only the host. An implementation that compares the host alone passes both planned tests. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename refuses a world that it cannot move"],"These paths are the character file, its scripts directory, the game file and the scripts directory of the game."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | The requirement covers a symbolic link at the game file and at the game scripts directory, but task 5.2 tests the link check only on the character file and on its scripts directory. |
| R-11 | 1 | 1 | should-fix | deviates-design | unmet-requirement | ["artifact",["specs/world-rename/spec.md","Requirement: A rename refuses a world that is not disconnected"],"A world that waits for its disconnect after a remove SHALL get the same refusal."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | scope? in-change 0.92 | A world that waits for its disconnect after a remove is not in `applied`, so check 2 refuses it first. Its error then lacks the 'disconnect first' text that the requirement asks for, and no test covers this case. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a backup that does not check"],"A line does not have the fields of its format."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | No test checks that an event line has exactly the fields of its header's version. read_event takes no version, so a single struct with an optional world_key would accept a v2 line with no key or a v1 line with one. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-core/src/journal/file.rs",1503] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | Two unit tests use user_version 2 as 'another format': `another_format_is_refused` and the check_header test. Format 2 is the current format after this change, so both test a value inside the range, and no task moves them to format 3. |
| R-14 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The migration runs through rusqlite_migration, and rusqlite goes back to 0.43"],"The hook gives each distinct world name a new key and writes each row with the hash of D2."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | The M2 hook and the v1 restore both re-key each world name and recompute each hash with D2; the design plans two separate implementations. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D13: The API and the verb"],"`world` with the new value `renamed` of `WorldChange`"] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  |  | D13 and task 5.1 add the value `renamed` to `WorldChange`, but in the proto `WorldChange` is a message with one `world` field. The values are in `WorldChangeKind`. The plan does not say where the CLI gets `<new>` for its line. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"A full disk gives an error with the path. The old file stays, and the guide states the need."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? should-fix 0.84 | The mitigation of the disk-space risk says the guide states the need, but no task or part of D15 names the disk space. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The guide says that a new backup is due after the migration."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? should-fix 0.85 | The mitigation of the risk of old backup hashes says the guide asks for a new backup after the migration, but task 4.4 does not name it. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D10: The secret item moves by a read, a store and a delete"],"S2 calls `store` with the `ItemInfo` of `<new>`, and S10 calls `delete` for the old reference."] | fixed | e960774b85738f7a0f54892453cfa5b5a249c134 | 1 |  | severity? should-fix 0.68 | S2 stores the new item in the store of `[secrets].store`, not in the store of the old item. A server with no store fails at S2, after S1, and undoes. A server whose store is now 1Password moves a Keychain item to 1Password. No check of D9 covers this, and Not covered does not list it. |
| R-19 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"plan-approach partial"] | accepted | ticket: none; reason: The owner accepted the two gaps on 2026-12-15. The author checked both facts in the session: the rusqlite limits of refinery and rusqlite_migration on crates.io and in the library repository, and the history of the pin with git show fbf5ed88. |  |  |  | lens plan-approach reported partial, gaps: 2 |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/world-rename/.openspec.yaml | 40f313ba93c939daee5a683c9b23bdfdd5df4a52 |  |
| openspec/changes/world-rename/clarify.md | a525075acfff0db2976278bd27fd9075fa6701fa |  |
| openspec/changes/world-rename/design.md | 739764818276adfcd2e88fc4777952e953de0d65 |  |
| openspec/changes/world-rename/proposal.md | 60469be4777e278529c0cd9ed1002e006ca5c907 |  |
| openspec/changes/world-rename/specs/event-journal/spec.md | 9c36cd44c3e87a013726d29aaba3f66d3c7c1c21 |  |
| openspec/changes/world-rename/specs/journal-backup/spec.md | f4e4bc389960537e7dac823b6536d1bb7b8ca227 |  |
| openspec/changes/world-rename/specs/journal-migration/spec.md | f877811610537a0b344b72feaa06554d25a0b25f |  |
| openspec/changes/world-rename/specs/telemetry/spec.md | 95c60a1a33460d879d7b204b3f5b91953995d751 |  |
| openspec/changes/world-rename/specs/world-rename/spec.md | fc0e4b1ee4d7accf89d48d59b81c40c21c6f7274 |  |
| openspec/changes/world-rename/tasks.md | sha256:8259c9286dd0d91b847cfbf7682dd62bba8baf9be069e13aac17f274e853ae80 |  |
