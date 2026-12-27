---
verdict: approve
phase: plan
reviewed_at: 2026-12-27T15:17:29+00:00
head: dd3c81c843b5f7af4bb5096739bb1cd33a7e3924
round: 2
next_id: 19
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
| The key of the journal is the id of a world. Its form stays, so the journal needs no migration and no hash changes. | goal | Each world of the journal has an id; A restore gives each world the id of the backup |
| A world gets its id when the server first loads it from the configuration, and not at its first event. | goal | A world has an id from the system; Each world of the journal has an id; A journal in memory gives ids; The server lists a world only with an id |
| The presence file names a world by its id. | goal | The presence file names a world by its id |
| It ships a migration with `rusqlite_migration`, a copy of the file first, and a test that opens a file of format 1. Each presence record stays. | goal | The server moves a presence file of the format 1; The server copies a presence file before it moves it |
| The API gives the id of each world, and the client model interface holds it. | goal | Each answer of the API that names a world gives its id; A snapshot gives the id of each world |
| A configuration file keeps the name. At the load, the server finds the id for the name. | goal | A world has an id from the system; Each world of the journal has an id |
| `mu world rename` changes the name in the journal and in each configuration file that holds it. No other stored record changes. | goal | A renamed world keeps its positions; A rename refuses a name that the journal knows; A world has an id from the system |
| A person sees the id only on request - in `--json` output and in the backup file. | goal | mu world list prints the id on request; Each answer of the API that names a world gives its id |
| No command takes an id, and the requests by id are issue 924. | goal | Each answer of the API that names a world gives its id; A snapshot gives the id of each world |
| `mu world list --json` asks the server. | goal | mu world list prints the id on request |
| `mu.world.id` gives the id. | goal | The key id of mu.world holds the id of the world; A script knows its world and the origin of a line |
| The telemetry gets `mu.world.name` and `mu.world.id`. | goal | The telemetry of the server names a world by its id too; The client library makes a span for each call |
| A world which is removed and added again keeps its id. | goal | A world has an id from the system |
| A value with an id which the journal does not hold goes while its record stays. | goal | The positions belong to one journal; The server moves a presence file of the format 1 |
| The key that the journal holds for a world is the id of the world. Its form, a ULID, stays. The journal file keeps its format, and no hash changes. | what-changes | Each world of the journal has an id; A restore gives each world the id of the backup |
| When the server loads a world from the configuration, the world gets its id. It no longer waits for its first event. A journal in memory gives ids too, and loses them at a restart. | what-changes | A world has an id from the system; Each world of the journal has an id; A journal in memory gives ids; The server lists a world only with an id |
| The presence file moves to the format 2, which names a world by its id. The move is a migration through `rusqlite_migration`. The server first copies the file to `<journal>.presence.format-1`. Each presence record stays. | what-changes | The presence file names a world by its id; The server moves a presence file of the format 1; The server copies a presence file before it moves it; A renamed world keeps its positions |
| A value of the presence file that names an id that the journal does not hold goes, and its record stays. This holds in the migration, after a restore and with another journal at the same path. | what-changes | The positions belong to one journal; The server moves a presence file of the format 1 |
| Each answer of the API that names a world gives the id beside the name. No request changes. | what-changes | Each answer of the API that names a world gives its id |
| `WorldInfo` of the client model interface gets the field `id`. | what-changes | A snapshot gives the id of each world |
| `mu world list` gets the flag `--json`. With it, the verb asks the running server and prints the name, the id and the state of each world. | what-changes | mu world list prints the id on request |
| **BREAKING**: the Lua key `mu.world.id` gives the id of the world. Before, it gave the name. `mu.world.name` gives the name. | what-changes | The key id of mu.world holds the id of the world; A script knows its world and the origin of a line |
| **BREAKING**: the telemetry field `mu.world` becomes `mu.world.name`, and a new field `mu.world.id` holds the id. | what-changes | The telemetry of the server names a world by its id too; A span for each API call; A span for each command of a world; A span for each connection of a world; Metrics of the journal; Metrics of the worlds; The gauge of the world state; Metrics of a failing journal; A span and a metric for each fetch of a picture; The span of a search carries its counts; The metric of the dropped prompts; A call that the server refuses for its scope leaves a span and a warning; The telemetry holds no presence; The client library makes a span for each call |
| A rename to a name that belongs to a removed world with no event takes the name. The id of that removed world goes. | what-changes | A rename refuses a name that the journal knows |
| The pages, the specs and the Rust code say "the id of a world" where they say "world key". | what-changes | Each world of the journal has an id |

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
| 1 | plan | pass | 055a18fb41b9d3ca85fd8e153688838a9fcba406 | e0f8b961852eb25b3fc36fb4e48a9a1319fd6aee53c6848c118a3340c179ec53 | 4a9f4389e3d3 | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | dd3c81c843b5f7af4bb5096739bb1cd33a7e3924 | 878e4f7eb0ed65ea399bb4de687594262ac650c33154a36af33159078db2c84f | 69cce5613983 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Requirement: The key id of mu.world holds the id of the world"],"WHEN a restore gives the world another id, the script SHALL read the new id from its next line on."] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | pap-1: The function that D6 names for the script load after a restore loads nothing: apply_scripts goes through Served::swap, which returns early when the scripts are the same, and a restore changes only the id. If one script of the world fails to load, swap also keeps the old hooks, which hold the old id.; ped-4: No test restores a backup for a world with one script that does not load. The function that apply_scripts uses is Served::swap: it does nothing for equal scripts, and after one failed script it keeps the old hooks. If D6 follows it, the good scripts of that world keep the id from before the restore. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: Each answer of the API that names a world gives its id"],"Each message of the API that the server sends and that names a loaded world SHALL hold the id of that world beside its name."] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? should-fix 0.78 | The requirement asks for the id in each message that names a loaded world, but D10 gives none to StopServerResponse and RestartServerResponse, whose field live_worlds lists the names of loaded worlds. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The ids after a restore"],"The store builds the scripts of each applied world again"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | D6 takes the applied worlds for each world with scripts, which is not so in the code. The applied set holds the configured worlds and no fake world, but a fake world runs the global scripts, so its mu.world.id keeps the id from before the restore. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D13: Lua"],"The store asks `Journal::world_id` for the name before it builds the Lua state of a world"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | D13 and D4 do not fit the start in the code. Host::serve builds the Lua state of each world before it picks the journal and before it calls serve, where D4 puts the first request for the ids. The Store holds no journal, and the host, not the store, loads the scripts of a fake world. So the first world_id runs where no ServeError::WorldId can come out. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D12: `mu world list --json`"],"The value of `state` is the word that `mu server status` prints for a world."] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | pap-5: D12 takes the value of state from the word that mu server status prints for a world, but that verb prints no state of a world. It prints only the count of the connected worlds, so the four values of the JSON output are not defined.; pfi-3: D12 takes the `state` word from `mu server status`, which prints no word for a world, only a count. So the builder has no named source and can write another list of the words that `WorldState::name` and `WorldStatus::name` already hold. |
| R-6 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["tasks.md","10. The whole change"],"Make sure that each hit that stays is in that list."] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | scope? deviates-design 0.65; severity? blocker 0.84 | Task 10.1 lists the hits of the search for world key that can stay, but the list does not fit the specs at head. The hash chain requirement of event-journal says world key in its text and in a step, no delta changes it, and the spec journal-backup says it too. So the task cannot pass as written, and the spec keeps the old word. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/event-journal/spec.md","Scenario: A journal that fails at an add"],"the answer holds a failure that names the journal, and `ListWorlds` does not hold `alpha/aria`"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? suggestion 0.70 | The covering test of the scenario 'A journal that fails at an add' runs on Portal in mu-core, so it reads neither the answer of AddWorld nor ListWorlds. Today the store reports Added beside the failure for each failed portal.add, and no planned test fails if store.rs keeps that. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","8. The telemetry"],"-E 'test(telemetry) \| test(span) \| test(metric)'"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | The filter of task 8.1 does not run most of the tests that prove its scenarios. A test() filter of nextest matches the name of a test and not its file, so the new a_call_for_an_unknown_world and existing tests such as events_of_a_world, gauge_shows_reconnecting and failed_tries_are_counted are left out. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: The gauge of the world state"],"Its value SHALL be 1 for the current state of the world, and 0 for each state that it left."] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | After a restore the gauge mu.world.state keeps the value 1 for `disconnected` under the old id of the world. The session records the 1 at its start with the id of the load, refresh_ids then changes the id, and each later 0 goes out under the new id. No decision and no task clears the old series. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The portal keeps the id of each listed world"],"For a caller that did not ask first, a world with no id gets one error in the log and is not listed."] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | D3 gives Portal::start its own guard for a world with no id, and no task tests it. The test of I3 fails an add only, and the start test of task 3.2 stops in serve before Portal::start runs. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/event-journal/spec.md","Requirement: The server lists a world only with an id"],"the answer or the notice of the load SHALL say that the journal failed"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | After a load that failed because of the journal, the applied set of the store still holds the world. The next reload finds no difference and never lists the world, also when the journal works again. If its file changes, the reload takes the branch Change, which drops the error of portal.add and reports Changed. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/device-presence/spec.md","Scenario: A current world after a restore"],"the record of `desk` has no current world, until `desk` reports again"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | D9 drops the current world of each record after a restore, but not the one that each attached client holds. When one of two clients of a device detaches, settle copies the world of the other client into the record, so the dropped id comes back. The planned test has one client. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/event-journal/spec.md","Scenario: A journal file of an older build"],"a journal file of the format 4 that an older build wrote, with events of `alpha/aria` under the key `<id>`"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | The test a_journal_file_of_an_older_build has no source for a file of an older build. The fixtures hold journal files of the formats 1 to 3 and none of the format 4, and task 3.3 names none. If the test writes the file with the new build, it proves only that the build reads its own file. |
| R-14 | 1 | 1 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","D7: `private_file` takes a list that is not static, and makes the copy"],"For a missing or an empty copy, it makes the file with `create_new` and the mode 0600"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | D7 adds a second copy-before-migration to `<path>.format-<n>` and drops the `.part`-then-rename of the journal's copy, so a stop during `VACUUM INTO` leaves a partial file at the final copy path. Reuse does not name the journal routine. |
| R-15 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The ids after a restore"],"with the function that `apply_scripts` uses for a changed script, and gives them to the portal with `Portal::set_hooks`."] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? blocker 0.68 | The pattern that D6 and Reuse name for the reload of scripts cannot do it: `Served::swap`, which `apply_scripts` uses, returns early for unchanged scripts, and `with_hooks` builds the setup of a world, not a reload. After a restore no Lua state gets the new id. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: The ids after a restore"],"gives them to the portal with `Portal::set_hooks`"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? should-fix 0.64 | A server that waits for a restore keeps the notes of the first script load until the release. The second load of D6 adds its own notes to that list, so each script error and each log line of a load is recorded two times after a restore. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: The ids after a restore"],"runs these steps before it releases the portal"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? should-fix 0.75 | The load of the scripts at a restore records each note of a load two times. A held session keeps the notes of the first load and adds those of the new load, and the release records both. So a world with a script that does not load gets two script errors after a restore. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: A rename in the journal"],"If the new name has a row and no event, the journal deletes that row and then gives the name to the row of the old name"] | fixed | f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? should-fix 0.74 | A rename can drop the id of a removed world with no event while a record of the presence still holds that id as its current world. The presence drops an unknown id only at a load or a restore, so until the next start an answer has an id with no name, and D9 does not say what it writes. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/world-id/.openspec.yaml | 385ccbe5b11441954e5b96676b60624374d1dc5a |  |
| openspec/changes/world-id/clarify.md | 7a5c8bfbfc4bdc2ed68c72b03505186c0de85dd6 |  |
| openspec/changes/world-id/design.md | 746215e625e8e8254604a603ab151e46038257ef |  |
| openspec/changes/world-id/explore.md | 0d58221a9527430c7a27b0dfc2dd1d5452dfa907 |  |
| openspec/changes/world-id/proposal.md | f6683c2b638441fb02cdddcf0e0b3f3a2540def4 |  |
| openspec/changes/world-id/specs/client-connection/spec.md | 2ea10cd1fc9ac6b12bd61d2725507c1a3f8f0091 |  |
| openspec/changes/world-id/specs/client-model/spec.md | 53d1e783b380dfdd56d81fd201bd19197a0382d3 |  |
| openspec/changes/world-id/specs/device-presence/spec.md | 554b74ac199a9fac19410c7cf90d85e5d8d3cddd |  |
| openspec/changes/world-id/specs/event-journal/spec.md | 82534ed65adacd4f04b01bce87da6726a68533fd |  |
| openspec/changes/world-id/specs/ids-and-names/spec.md | c7021268df5f4350bb7b983a20f2106899ee0e44 |  |
| openspec/changes/world-id/specs/lua-scripts/spec.md | 1b4025d2e6ea6686b492055cceb4940f931cfc5b |  |
| openspec/changes/world-id/specs/telemetry/spec.md | d5058191c8ddd78f17c1b1cf59fb04a1d1e8b556 |  |
| openspec/changes/world-id/specs/world-rename/spec.md | dcedf89f749b2345b2ec3b68a32c7b0293a72ef0 |  |
| openspec/changes/world-id/tasks.md | sha256:d2791d05efabee8a6e6d5d04f5d2706c4c8b081df0be1f955e02cbbb805a06e3 |  |
