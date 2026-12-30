---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-30T13:47:04+00:00
head: fae3404a0e3aae5020f9ae31b6d96e8c282f46d2
round: 1
next_id: 13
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
| This change updates those requirements and scenarios to what `mu` does. | goal | mu config show prints the defaults of a table that the server does not send; A link to nothing under scripts counts by its name; A restored journal has the identity of its backup; A restore refuses a backup that fails its check; A restore reads a backup of the version 1; A failed step undoes the steps before it; A restart brings the worlds back |
| It changes no code, unless a scenario has no test. | goal | A link to nothing under scripts counts by its name |
| `config-store`: `mu config show` prints the defaults of the tables `seen` and `time-dividers` if an older server does not send them (#896). | what-changes | mu config show prints the defaults of a table that the server does not send |
| `world-config`: under `scripts`, a link to nothing counts by its name. `mu` ignores it, unless it has the name of a Lua file (#387). | what-changes | A link to nothing under scripts counts by its name |
| `world-config`: the requirement "The tables and arrays of a layer" gets the name "The tables of a layer", because a layer has no array at its top level (#470). | what-changes | none |
| `journal-backup`: the text says "id" and not "key" for the id of a world. The field `world_key` keeps its name (#1021). | what-changes | A restored journal has the identity of its backup; A restore refuses a backup that fails its check; A restore reads a backup of the version 1 |
| `world-rename`: the error of a failed undo says when the world itself is out of the server (#1021). | what-changes | A failed step undoes the steps before it |
| `server-process`: a world that the server was about to connect by itself comes back after a restart (#1021). | what-changes | A restart brings the worlds back |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | No ADDED or MODIFIED requirement and no read check of a task carries the new name of the layer requirement. The RENAMED section of the delta does make the rename, so the gap is the missing check in tasks.md and not the rename itself. | proposal.md > What Changes — "`world-config`: the requirement "The tables and arrays of a layer" gets the name "The tables of a layer", because a laye" | Add a read check to a task of tasks.md: a read of the world-config delta of this change that states that the requirement on the tables of a layer gets a name with no arrays in it. |  | severity? should-fix 0.75 | unmet-requirement |
| R-2 | plan-approach | should-fix | in-change | The design cites the requirement "Each character file makes one world" for the path scripts alone, but that requirement makes every link to nothing an error. The new requirement ignores most links under scripts, so after the archive the spec holds two rules that contradict each other. | design.md > Not covered — "it is an entry that cannot be read, and the requirement "Each character file makes one world" makes it an error." | Add "Each character file makes one world" to the MODIFIED requirements of world-config, and except there a link to nothing under scripts that the new requirement ignores. The new text needs the owner's yes, as each other row did. |  | severity? blocker 0.69 | next-change |
| R-3 | plan-approach | should-fix | deviates-design | D4 rejects a test of the whole restart scenario because the binary has no slow store. The binary reads op:// through a program that server.toml names, and a test of the binary already holds the password read of an autoconnect world open with the fake op. | design.md > D4: Two tests decide the restart scenario — "A test of the whole scenario with a slow store needs a store that the binary does not have."; scope basis: design.md > D4: Two tests decide the restart scenario — "A test of the whole scenario with a slow store needs a store that the binary does not have." | Add one test of the binary that holds the read with the fake op in the mode wait, runs mu server restart, ends the wait and checks that the game gets a connection. Or keep the two tests and give D4 a reason that holds, such as the cost of that test. |  | scope? in-change 0.67 | false-test |
| R-4 | plan-edges | should-fix | in-change | The standing rule that every entry that cannot be read, such as a link to nothing, is an error has no exception for scripts, so after the archive two requirements of world-config give opposite results for scripts/global/.#a.lua. | specs/world-config/spec.md > Requirement: A link to nothing under scripts counts by its name — "THEN the server SHALL ignore the link, also in the place of the directory of a layer" | Add one sentence to the new requirement that says it replaces, for a link under scripts, the rule of "Each character file makes one world". The changed text needs the yes of Sean. |  |  | next-change |
| R-5 | plan-edges | should-fix | in-change | Task 2.2 covers "A restored journal has the identity of its backup" but its command runs only the test of the world id, so the check passes with the scenario "The journal goes on after a restore" broken. | tasks.md > 2. The scenarios with a test — "-E 'test(=a_restored_world_keeps_its_key)'`. Covers: A restored journal has the identity of its backup" | Name the scenario in task 2.2 and add `\| test(=the_journal_goes_on_after_a_restore)` to its filter. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | Task 2.3 covers "A restore refuses a backup that fails its check" but names tests for three of its seven scenarios. A changed text, A backup that ends early, A later version and A line that is not JSON have no named test. | tasks.md > 2. The scenarios with a test — "the scenarios "A version 2 line with no world id", "A version 1 line with a world id" and "A world id with two names" pa" | Name the four scenarios in task 2.3 and add a_changed_text_names_its_line, a_backup_that_ends_early_fails, a_later_version_names_line_1 and a_line_that_is_not_json_names_its_line of crates/mu-cli/tests/journal_backup.rs to its filter. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | Task 2.5 covers "A failed step undoes the steps before it" but names a test for its two new scenarios only. The scenarios of the layer file, of the journal that refuses and of the undo that fails have no named test. | tasks.md > 2. The scenarios with a test — "-E 'test(=an_undo_that_cannot_add_the_world_again)'`. Covers: A failed step undoes the steps before it" | Name the three scenarios and run a_failed_layer_write_undoes_the_rename and an_undo_that_fails_names_the_leftovers of crates/mu-cli/tests/world_rename.rs, and a_journal_that_refuses_the_rename_undoes_the_files of crates/mu-server/tests/store.rs. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | Tasks 2.6 and 2.7 cover "A restart brings the worlds back" but no command runs a test of five of its scenarios: a world that waits, a world disconnected by hand, a new world, a bad record and a removed world. | tasks.md > 2. The scenarios with a test — "-E 'test(=hand_connected_world_comes_back)'`. Covers: A restart brings the worlds back" | Name the five scenarios in task 2.7 and add waiting_world_comes_back, disconnected_world_stays_down, new_world_follows_autoconnect, bad_restart_record_warns and removed_world_is_ignored of crates/mu-cli/tests/server_control.rs to its filter. |  |  | false-test |
| R-9 | plan-fit | should-fix | in-change | The new link requirement of world-config states again the name rule by which the requirement 'A script is a file in the directory of its layer' ignores an entry under scripts. | specs/world-config/spec.md > Requirement: A link to nothing under scripts counts by its name — "IF the name of a link to nothing under `scripts` starts with `.`, or does not end in `.lua` in any case, THEN the server" | Say in the new requirement that a link to nothing under `scripts` counts as a file of its name, also in the place of a layer directory, and leave the name rule to the existing requirement, by its name. Keep the scenarios. The text was approved by row, so ask Sean for the new words. |  |  | drift |
| R-10 | plan-edges | suggestion | in-change | The requirement holds for a reply that lacks only one of the two tables, but the scenario and the test use a reply that lacks both. No artifact lists a reply with one table. | specs/config-store/spec.md > Requirement: mu config show prints the defaults of a table that the server does not send — "its reply holds no table `seen` or no table `time-dividers`" | Add a case to the tests of crates/mu-cli/src/config_verb.rs: a reply with the table seen, idle_minutes 30, and no time-dividers prints 30 and the two defaults of time-dividers. Or list the input under Not covered. |  | severity? should-fix 0.66 |  |
| R-11 | plan-edges | suggestion | in-change | Under scripts, mu also ignores a link that it cannot follow for another reason than a missing path. A link at scripts/games/alpha to a directory that the user cannot read drops the scripts of the game with no message, and no artifact lists it. | specs/world-config/spec.md > Requirement: A link to nothing under scripts counts by its name — "A link to nothing is a symbolic link to a path that does not exist." | List under Not covered: a link under scripts that loops or whose target has no read permission is ignored by its name too, in contrast to "an entry that cannot be read" of "Each character file makes one world". |  | scope? beyond-scope 0.70 |  |
| R-12 | plan-edges | suggestion | in-change | A world that the server is about to connect counts as not disconnected here, and the force rule of the same spec refuses a stop or a restart for a world that is not disconnected. mu does not count such a world for the force rule, and no artifact says so for mu server stop. | specs/server-process/spec.md > Requirement: A restart brings the worlds back — "A world that the server was about to connect by itself SHALL count as not disconnected." | Say under Not covered that the force rule reads only the state of the world, or limit the new sentence to what the new server connects. |  |  |  |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-9 | should-fix | accepted | The owner wants a requirement that a reader understands with no other requirement, so the new requirement states the name rule itself. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fae3404a0e3aae5020f9ae31b6d96e8c282f46d2 | 4e971051b60095e5e0605441866f19fa3bb53bb7965e32fb45a5c5d3d126f517 | b06fb5c32a01 | changes-requested | 12 | 0 | 0 | 0 |  |

## Judge

judge: 24 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: pap-3 follows the rule of the intent map, which takes only a requirement or a read check as a carrier. The delta itself makes the rename correctly, so the built spec would be right also without the fix.
- plan-approach: The text of issue #1111 and of its follow-up issues is not in the inputs, so the rows of the change are judged against the goal, the proposal and clarify.md alone.
- plan-approach: The scenarios that move to the two renamed requirements of journal-backup, and the unchanged scenarios of the modified requirements of world-rename and server-process, equal the text at head.
- plan-approach: The new requirement says that the server ignores a link to nothing in the place of a layer directory. A rename of a world still refuses such a link, and a requirement of world-rename at line 181 states that.
- plan-edges: I1: A field of the tables seen and time-dividers prints its default when the reply holds no such table \| enforced at crates/mu-cli/src/config_verb.rs field_value \| boundary test tables_that_an_older_server_does_not_send_have_their_defaults, for both tables missing only
- plan-edges: I2: A link to nothing under scripts is an error only with the name of a Lua file \| enforced at crates/mu-core/src/world/snapshot.rs other_of_scripts \| boundary test a_link_to_nothing_under_scripts_counts_by_its_name and tasks 1.1 and 1.2. The case of .LUA is held by the_snapshot_keeps_lua_files through the shared is_lua_name
- plan-edges: I3: A restore gives a world the id that the backup holds \| enforced at crates/mu-core/src/journal/file.rs \| boundary test a_restored_world_keeps_its_key
- plan-edges: I4: The error of an undo names a world that is out of the server \| enforced at crates/mu-server/src/store/rename.rs undo \| boundary test an_undo_that_cannot_add_the_world_again
- plan-edges: I5: The record of a restart holds a world as up while the server connects it by itself \| enforced at crates/mu-server/src/control.rs records \| boundary test a_world_that_the_server_connects_soon_records_up and a_restart_during_the_password_read_of_the_start_records_the_world_up
- plan-edges: I6: One world name never has two ids in a restored backup, and one id never has two names \| enforced at crates/mu-core/src/journal/file.rs \| boundary test a_world_name_with_two_ids_is_refused and an_id_with_two_world_names_is_refused
- plan-edges: Probe of target/debug/mu, as built in the checkout, with mu world list: a link to nothing at scripts/global/B.LUA gives exit 1 and names it. A link to itself at scripts/global/x and a link at scripts/games/alpha to a directory with no read permission give exit 0 and an empty stderr.
- plan-edges: The tests that ped-2 to ped-5 ask for exist, and mise run check of task 3.2 runs them. The gap is that no covering task names them, so the severity is should-fix and not the blocker of uncovered-scenario.
- plan-edges: The two requirements of journal-backup that move under a new name keep each scenario and each condition. No check is weakened.
- plan-fit: The one row of Reuse fits: crates/mu-cli/tests/world_config.rs holds the closest pattern for the two binary tests, with its support helpers.
- plan-fit: The two binary tests of D3 overlap the unit test in crates/mu-core/src/world/snapshot.rs by intent: D3 names that test and the gap that it leaves.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`world-config`: the requirement \\"The tables and arrays of a layer\\" gets the name \\"The tables of a layer\\", because a layer has no array at its top level (#470)."] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | severity? should-fix 0.75 | No ADDED or MODIFIED requirement and no read check of a task carries the new name of the layer requirement. The RENAMED section of the delta does make the rename, so the gap is the missing check in tasks.md and not the rename itself. |
| R-2 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","Not covered"],"it is an entry that cannot be read, and the requirement \\"Each character file makes one world\\" makes it an error."] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | severity? blocker 0.69 | The design cites the requirement "Each character file makes one world" for the path scripts alone, but that requirement makes every link to nothing an error. The new requirement ignores most links under scripts, so after the archive the spec holds two rules that contradict each other. |
| R-3 | 1 | 1 | should-fix | deviates-design | false-test | ["artifact",["design.md","D4: Two tests decide the restart scenario"],"A test of the whole scenario with a slow store needs a store that the binary does not have."] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | scope? in-change 0.67 | D4 rejects a test of the whole restart scenario because the binary has no slow store. The binary reads op:// through a program that server.toml names, and a test of the binary already holds the password read of an autoconnect world open with the fake op. |
| R-4 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["specs/world-config/spec.md","Requirement: A link to nothing under scripts counts by its name"],"THEN the server SHALL ignore the link, also in the place of the directory of a layer"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | The standing rule that every entry that cannot be read, such as a link to nothing, is an error has no exception for scripts, so after the archive two requirements of world-config give opposite results for scripts/global/.#a.lua. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"-E 'test(=a_restored_world_keeps_its_key)'`. Covers: A restored journal has the identity of its backup"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Task 2.2 covers "A restored journal has the identity of its backup" but its command runs only the test of the world id, so the check passes with the scenario "The journal goes on after a restore" broken. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"the scenarios \\"A version 2 line with no world id\\", \\"A version 1 line with a world id\\" and \\"A world id with two names\\" pass"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Task 2.3 covers "A restore refuses a backup that fails its check" but names tests for three of its seven scenarios. A changed text, A backup that ends early, A later version and A line that is not JSON have no named test. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"-E 'test(=an_undo_that_cannot_add_the_world_again)'`. Covers: A failed step undoes the steps before it"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Task 2.5 covers "A failed step undoes the steps before it" but names a test for its two new scenarios only. The scenarios of the layer file, of the journal that refuses and of the undo that fails have no named test. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"-E 'test(=hand_connected_world_comes_back)'`. Covers: A restart brings the worlds back"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Tasks 2.6 and 2.7 cover "A restart brings the worlds back" but no command runs a test of five of its scenarios: a world that waits, a world disconnected by hand, a new world, a bad record and a removed world. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["specs/world-config/spec.md","Requirement: A link to nothing under scripts counts by its name"],"IF the name of a link to nothing under `scripts` starts with `.`, or does not end in `.lua` in any case, THEN the server SHALL ignore the link"] | accepted | ticket: none; reason: The owner wants a requirement that a reader understands with no other requirement, so the new requirement states the name rule itself. |  |  |  | The new link requirement of world-config states again the name rule by which the requirement 'A script is a file in the directory of its layer' ignores an entry under scripts. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/config-store/spec.md","Requirement: mu config show prints the defaults of a table that the server does not send"],"its reply holds no table `seen` or no table `time-dividers`"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | severity? should-fix 0.66 | The requirement holds for a reply that lacks only one of the two tables, but the scenario and the test use a reply that lacks both. No artifact lists a reply with one table. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/world-config/spec.md","Requirement: A link to nothing under scripts counts by its name"],"A link to nothing is a symbolic link to a path that does not exist."] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | scope? beyond-scope 0.70 | Under scripts, mu also ignores a link that it cannot follow for another reason than a missing path. A link at scripts/games/alpha to a directory that the user cannot read drops the scripts of the game with no message, and no artifact lists it. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/server-process/spec.md","Requirement: A restart brings the worlds back"],"A world that the server was about to connect by itself SHALL count as not disconnected."] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | A world that the server is about to connect counts as not disconnected here, and the force rule of the same spec refuses a stop or a restart for a world that is not disconnected. mu does not count such a world for the force rule, and no artifact says so for mu server stop. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/change-spec-config-journal/.openspec.yaml | 1ccef7431f2c4b0468bd9759a8eb1b46b3b6d120 |  |
| openspec/changes/change-spec-config-journal/clarify.md | bd48dbbe6428afae2b2ea56c2e206b65e0129db9 |  |
| openspec/changes/change-spec-config-journal/design.md | 1ed7e7137d7e62cb6356262fb58d2a2df344e1cb |  |
| openspec/changes/change-spec-config-journal/explore.md | 01d32034bbf362ef821c61ede874b8c2ef4c2124 |  |
| openspec/changes/change-spec-config-journal/proposal.md | 0b8f877ffbad81da19ef6ba5f440754511c3a6a1 |  |
| openspec/changes/change-spec-config-journal/specs/config-store/spec.md | a4c13688a2900588521c9d5b48b842fb882f05af |  |
| openspec/changes/change-spec-config-journal/specs/journal-backup/spec.md | 7591ffd62f8d367c6ab2642f5595d88f68d9fdb8 |  |
| openspec/changes/change-spec-config-journal/specs/server-process/spec.md | b312017cbe82be185eef7d77053e7aa3148ce507 |  |
| openspec/changes/change-spec-config-journal/specs/world-config/spec.md | d08a39e1f9267d79537a671e93b517bc817e2ed6 |  |
| openspec/changes/change-spec-config-journal/specs/world-rename/spec.md | 241544871cadd3704e35bcb6645be29b11063a75 |  |
| openspec/changes/change-spec-config-journal/tasks.md | sha256:25ecc122f00d99e50bdd097d63772a2b6d95c204c61e3249a2185b934d7f9fca |  |
