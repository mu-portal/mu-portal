---
verdict: approve
phase: plan
reviewed_at: 2026-12-15T00:41:11+00:00
head: bd737f9c47c65f5488d558718cdfd96eb9fa6a56
round: 2
next_id: 17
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
| we probably need to proceed with a db backup/restore functionality | goal | mu journal backup writes the journal to a file; A backup holds the events up to its start; A backup refuses what it cannot write; mu journal restore puts a backup in the place of an empty journal; A restored journal keeps the identity of the backup; A restore refuses a journal that holds events; A restore refuses a backup that does not check; A refused backup names its first bad line; Each journal has a journal id |
| jsonl with a schema is probably right? | goal | mu journal backup writes the journal to a file; The header of a backup names the journal; An event line holds each field of the event; The repository defines the lines of a backup with a JSON Schema |
| the right UX where the server may not be local, or have an easily reachable filesystem | goal | mu journal backup writes the journal to a file; mu journal restore puts a backup in the place of an empty journal; mu journal restore starts no server |
| should 573 really be 'backup / restore' or 'checkpoint / restore'? 1 | goal | A restored journal keeps the identity of the backup; Each journal has a journal id |
| but --wait-for-restore ? | goal | A server can wait for a restore; The worlds connect after a restore; A wait for a restore needs a journal with no events; A restore ends each open stream |
| New verb `mu journal backup <file>`. It asks the server for the whole journal through a new streaming API call, and writes it to `<file>` as JSON Lines. The first line is a header. It holds the format of the backup, the `mu` version, the journal id and the creation time of the journal. It also holds the anchor and the head of the chain. Each other line is one event with each field, its origin and its hash. The verb refuses a `<file>` that exists, and writes the file with the mode 0600. | what-changes | mu journal backup writes the journal to a file; A backup holds the events up to its start; The header of a backup names the journal; An event line holds each field of the event; A backup refuses what it cannot write |
| New verb `mu journal restore <file>`. It sends a backup to the server through a new client-streaming API call. The server checks the backup, writes a new journal file from it, and puts it in the place of its journal. The restored journal has the same journal id, numbers, hashes and origins as the backup. | what-changes | mu journal restore puts a backup in the place of an empty journal; A restored journal keeps the identity of the backup; A restore refuses a backup that does not check; A refused backup names its first bad line; mu journal restore starts no server; Each journal has a journal id |
| A restore needs a journal file that holds no events. A server with a memory journal refuses it. | what-changes | A restore refuses a journal that holds events |
| New flag `mu server --wait-for-restore`. The server starts and serves the API, but connects no world until a restore ends. Until then it refuses each connect. A start with the flag refuses a journal that holds events. | what-changes | A server can wait for a restore; A wait for a restore needs a journal with no events |
| After a restore, the server ends each open stream, and connects each world with `autoconnect`. A client that subscribes again sees the journal id of the backup. | what-changes | A restore ends each open stream; The worlds connect after a restore |
| A JSON Schema file in the repository defines the lines of format 1 of the backup. | what-changes | The repository defines the lines of a backup with a JSON Schema |
| The user documentation gets a page about the backup and the restore. | what-changes | none |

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
| 1 | plan | pass | b0ed3dcb913b8704f2e654ce608bd0315553c2cf | dfef211b1c639b4dd336533f143a5c59e5a9e973d28898ed23a9164f0c594d7f | 72d96f770538 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | bd737f9c47c65f5488d558718cdfd96eb9fa6a56 | 7adc95b56c31f3b143e0b8bc7f2e7f43750ff09de957dff3c9ac063c2eb4c2c2 | 72d96f770538 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The user documentation gets a page about the backup and the restore."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  | severity? should-fix 0.83 | The What Changes item for the guide page has no requirement, and no decision produces it; only the Reuse list and task 5.1 name the page. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["clarify.md","Q4: A server that starts on an empty journal connects its autoconnect worlds and records events at once. How does a restore get a journal with no events?"],"The server gets the flag `--wait-for-restore`, which holds each connect until a restore ends."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | D5 and clarify Q4 assume that a server whose connects are held records no event. At head a world session records events with no connection: the script errors of its load at the start, and SETTINGS_APPLIED after a reload. A waiting server with such a world then holds events, and each restore into it fails with 'the journal holds events'. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: A restore ends each open stream through a new live channel"],"Each open receiver then gets `Closed`, and the stream of each subscriber ends."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | pap-3: D4 says a closed live channel only ends the streams of subscribers, who subscribe again. At head the task of the server handlers also holds a subscription, and it stops for good when that subscription ends. After a restore, the server handlers of an embedding host stop, and wait_idle then fails.; ped-10: The swap of D4 also closes the receiver of the server-handler task, and that task returns for good on a closed journal. On a host with server handlers, they stop after a restore. Neither a scenario nor Not covered names this. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: The restore verb never starts a server, and the backup verb does"],"`mu journal backup` reaches the server with `reached`, which starts one, as each verb that reads the server does."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | D8 picks `reached` because it starts a server. At head `reached` also puts the start, the first list and the whole call under one bound of the server wait, 5 seconds by default. A backup of a large journal is a streamed call, so it fails at that bound. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: A restore writes a new file beside the journal and swaps it under the lock"],"For each event, it computes the hash from the hash before it."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The restore check of D3 is weaker than `check`, which the reopen after the rename runs. A header whose journal_id alone is edited chains cleanly from its anchor_hash, passes the restore, and fails the genesis rule at the reopen. By then the rename has replaced the old file, so I1 has no old file to open again. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a backup that does not check"],"The last event does not equal `last_seq` and `last_hash` of the header."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The end-of-chain rule is an equality, and the plan tests only one side of it: a chain that ends early. No test sends a chain that runs past `last_seq`, or one that ends at `last_seq` with another `last_hash`. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a backup that does not check"],"A line does not have the fields of its format."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The refusal of a line that lacks a field of its format has no planned test. The tests cover a line that is not JSON, a changed text, a bad hash, a short chain and version 2, but no line that is valid JSON with a field missing. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a backup that does not check"],"The header names another `format`, or a `version` that the server does not read."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The refusal of a header with another `format` text has no planned test. Only `version` 2 is tested, so a reader that checks the version alone passes every planned test. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/journal-backup/spec.md","Requirement: The header of a backup names the journal"],"`last_seq` and `last_hash` SHALL name the last event of the backup. With no event, they SHALL name the anchor."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | No test restores a backup of zero events, a header whose `last_seq` and `last_hash` name the anchor. That empty edge reaches `finish` with no event inserted and swaps in a new journal id. The plan tests only the backup of an empty journal. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A server can wait for a restore"],"This SHALL hold for a connect at the start, a `Connect` call, and a world that an add or a reload brings with `autoconnect`."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The hold must also stop a world with autoconnect that a reload brings. The reload in store.rs calls `connect_as_server` directly, and D5 and task 2.4 gate only `Portal::connect` and the add. No task creates a gate or a test on that path. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/journal-backup/spec.md","Scenario: Events during a backup"],"a backup starts, and the journal records event 6 before the backup ends"] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The task for `a_backup_stops_at_its_head` does not say when event 6 is appended. If the append comes before the call, or after the server has read its only page of 256, the test passes even with no stop at `last`. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-core/src/journal/file.rs",232] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | The schema test of I7 uses only events that the fake world records now, so the times are mid-range. It never checks a `time_ns` that is negative or at the bounds of i64, which the journal stores. It never checks depth 255 or a text with a line break, so a schema pattern such as only digits for `time_ns` passes the test. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: A restore writes a new file beside the journal and swaps it under the lock"],"renames `<file>.restore` to the file and syncs the directory"] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  | severity? suggestion 0.75 | D3 repeats the build-beside, rename and directory-sync steps of `create` for the restore file instead of sharing them. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","4. The client and the verb"],"Add the unit tests `the_time_is_a_string`, `a_line_round_trips`, `a_later_version_is_refused` and `a_line_that_is_not_json_names_its_line`."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | `a_line_round_trips` is an example test of a round trip over an unbounded domain: any text, any i64 time, any depth and any list of streams. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: A restore writes a new file beside the journal and swaps it under the lock"],"A crash leaves a `<file>.restore`, which the next restore deletes first."] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  | severity? should-fix 0.73 | D3 names `<file>.restore` for the side file, but `create` uses `<path>.new` with a stale-file cleanup. The design gives no reason for a second name and a second stale rule. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"the crate `tempfile`, which `crates/mu-cli/Cargo.toml` already names for tests"] | fixed | 0277fe97206e0fba8d3801bd61133926e2c802b5 | 1 |  |  | D6 and the Reuse list say `tempfile` is already named in mu-cli for tests, and `jsonschema` is a new crate. Neither row says how the crates enter the workspace manifest. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/journal-backup/.openspec.yaml | 78a74d0926c280c9ffb243be0371b9ee05a1cbe2 |  |
| openspec/changes/journal-backup/clarify.md | a75cdb37aff2cc4040be7764e0b714994e040e13 |  |
| openspec/changes/journal-backup/design.md | a6017770336e2a1cbe8da18a86c85245188d1b35 |  |
| openspec/changes/journal-backup/proposal.md | 3b6bcc0b44444978c3563d5ca4a3181efd8f40f7 |  |
| openspec/changes/journal-backup/specs/event-journal/spec.md | b15c97ee424b3eb6e87aa40c8c9c0188f69973f4 |  |
| openspec/changes/journal-backup/specs/journal-backup/spec.md | 2704cef23cc2001380a52d21d90e4c8984a7acd5 |  |
| openspec/changes/journal-backup/tasks.md | sha256:1fd6ab7867c20358e60e83ef728ef16d11c47bba3e35dc3dff283d1e9dcbde63 |  |
