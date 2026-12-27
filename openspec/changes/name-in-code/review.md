---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-27T01:03:50+00:00
head: 6ec38288a001b2f2381d93000601a342c7284f32
round: 1
next_id: 16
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
| The types become `WorldName` and `BlockName`, with their modules, their error types and the variables that hold them | goal | none |
| The API fields get the name `name`, and each field keeps its number and its type | goal | The API says name for a name that a person chose |
| `DescribedBlock.name` becomes `kind` | goal | The API says name for a name that a person chose |
| `WorldInfo.id` of the client model interface becomes `name` | goal | none |
| `mu layout block-list --json` prints the name under `name` and the kind under `kind`, and the keys switch at once | goal | The JSON of a layout holds the name and the kind of each block |
| `mu world show` prints the name of a script under `name` | goal | Show lists the scripts of a world in their run order |
| Lua gets `mu.world.name`, and `mu.world.id` keeps the name for now | goal | A script knows its world and the origin of a line |
| No stored data changes | goal | none |
| the names of a line rule and of a script change in the code too | goal | none |
| The types `WorldId`, `BadWorldId` and `BlockId` become `WorldName`, `BadWorldName` and `BlockName`. Their modules, their constants, their functions and their test helpers change with them. | what-changes | none |
| Each field, variable, parameter and comment of the code that says id for the chosen name of a world, of a block, of a line rule or of a script says name, or the word of the thing, such as `world` or `block`. | what-changes | none |
| Four fields of the API get the name `name`: `World.id`, `OutputChange.id`, `SizeChange.id` and `DescribedBlock.id`. `DescribedBlock.name`, which holds the kind of the block, becomes `kind`. Each field keeps its number and its type, so the bytes on the wire stay the same. | what-changes | The API says name for a name that a person chose |
| In the client model interface, `WorldInfo.id` becomes `name`, and `PaneKey.id` becomes `block`. | what-changes | none |
| **BREAKING**: `mu layout block-list --json` prints the name of a block under the key `name` and its kind under the key `kind`. It prints no key `id`. Before, `id` held the name and `name` held the kind. | what-changes | The JSON of a layout holds the name and the kind of each block |
| **BREAKING**: `mu world show` prints the name of a script under the key `name` of its entry in `scripts`. Before, the key was `id`. | what-changes | Show lists the scripts of a world in their run order |
| The Lua table `mu.world` gets the key `name`. The key `id` stays and holds the same text, so no script breaks. | what-changes | A script knows its world and the origin of a line |
| The decision page "Ids and names" loses the part "The machine keys that keep `id`". It says that the code and each machine key say name, and it names `mu.world.id` as the one old key. | what-changes | task 5.1 |
| Two change notes that are not released yet say "id" for the name of a world. They get the word "name". | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The first sentence of the new API requirement is false after the change: the fields `Rename.from`, `Rename.to`, `hide` and `key` hold the name of a block or a world under neither `name` nor the word of the thing, and D4 renames only five other fields. | specs/ids-and-names/spec.md > Requirement: The API says name for a name that a person chose — "The schema of the API SHALL hold the name of a world and the name of a block in a field with the name `name`, or in a fi" | Delete the first sentence of the requirement, or limit it to the messages World, OutputChange, SizeChange and DescribedBlock. The second and the third sentence carry the ask. |  | severity? should-fix 0.68 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | No requirement and no read check carries the limit that no stored data changes. Invariant I4 and D12 state it, and review of the list of the changed files enforces it. | .openspec.yaml > goal — "No stored data changes" | Accept this row and cite I4, because the limit adds no behaviour that a new scenario could state. |  |  | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | No read check carries the item about the two older change notes: task 5.2 verifies them only with `mise run lint:changes`, which does not judge the word. | proposal.md > What Changes — "Two change notes that are not released yet say "id" for the name of a world. They get the word "name"." | Add to task 5.2 one `Verify by a read of` sentence for each of the two older notes, which states that the reader learns that the import filter and `mu world rename` work on the name of a world. Add one for the new note too. |  |  | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | No requirement and no read check carries the renames inside the code. Decisions D1, D2, D5 and D8 and tasks 2.1, 2.2, 2.4, 3.2 and 6.1 do produce them, so this row marks a missing carrier and no missing work. | .openspec.yaml > goal — "The types become `WorldName` and `BlockName`, with their modules, their error types and the variables that hold them" | Accept this row with the reason that the specs instruction keeps internal class and function names out of a spec, and cite D1, D2, D5 and D8. Do not add a requirement for a type name. |  |  | unmet-requirement |
| R-5 | plan-approach | should-fix | in-change | The spike also reads the API field `World.id`, which the plan does not know: task 2.3 builds the spike one time, and then task 3.1 renames the field and breaks that build with no check that shows it. | spikes/native-log/src/bin/nlog.rs:121 — "w.id == world && w.state.as_known()" | Add `spikes/native-log/src/bin/nlog.rs` to the use sites of D4, and let task 3.1 change line 121 and build the spike again. |  |  | next-change |
| R-6 | plan-approach,plan-edges | should-fix | in-change | pap-4: D1 says that the compiler enforces the new name of each function, but a function with its old name still compiles. The searches of task 6.1 match `id` only as a whole word or after six fixed prefixes, so they miss `id_of`, `run_ids`, `model_ids`, `script_ids_of_type` and test names such as `a_bad_id_is_a_usage_error`.; ped-3: D1 names the compiler as the enforcement for functions and constants, but the compiler accepts one that nobody renamed. The search of task 6.1 misses names with `id` inside, such as `SCRIPT_ID_MAX`, `id_of` and `run_ids`, and `## Not covered` lists only variables, parameters and comments. | design.md > D1: One table of rules gives each new name — "Enforced by: the compiler for each type, field, function, constant, macro and variant." | pap-4: Add to task 6.1 a search that finds `id` and `ids` as a part of a snake-case or upper-case identifier, such as `rg -n -i '(\\b\|_)ids?(_\|\\b)' crates -g '*.rs'`. State in D1 that the compiler finds only the use sites of a definition that the builder renamed.; ped-3: In task 6.1, replace the second pattern with `rg -n -i '\\bids?_\|_ids?(\\b\|_)' crates -g '*.rs'`. In D1, say that the compiler finds each use of a renamed item, and that the search of task 6.1 finds an item that nobody renamed. |  |  | next-change |
| R-7 | plan-edges | should-fix | in-change | The proposal guarantees that the text output of `mu layout block-list` does not change, but no test reads the kind in that output. After the rename, a leftover `block.name` in the text branch still compiles and prints the name for the kind: `1. main (main)`. | proposal.md > Choices that the owner notices — "The text output of `mu layout block-list` without `--json` does not change." | In task 3.1, change the test `the_data_source_of_a_table` of `crates/mu-cli/tests/layout.rs` so that the line starts with `1. main (output): `. Add the text output to `## Invariants` with this test. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | deviates-design | Invariant I1 has no test, and the planned tests cannot see its worst break. If the schema gets `kind = 1` and `name = 2`, the client and the server of one build still agree and both tests of D3 pass, but a client of an older build shows the kind as the name. | design.md > Invariants — "Test: none: review alone, with the command of D4."; scope basis: design.md > D4: The API keeps each number and each type — "Enforced by: review alone for the numbers and the types." | In task 3.1, add a test to the test module of `crates/mu-proto/src/lib.rs` that decodes fixed bytes, with field 1 `main` and field 2 `output`, as a `DescribedBlock` and reads `name` and `kind`. Do the same for field 1 of `World`, `OutputChange` and `SizeChange`. Name the test in I1. |  | scope? in-change 0.86 | wrong-behaviour |
| R-9 | plan-fit | should-fix | in-change | Task 4.1 adds the_keys_of_an_entry beside describe_gives_each_block, which has the same layout file, the same command and the same assertion on the five block names. | tasks.md > 4. The printed keys and Lua — "Add the test `the_keys_of_an_entry` to `crates/mu-cli/tests/layout.rs`, and change the test `describe_gives_each_block` " | In task 4.1 and the Reuse section, turn describe_gives_each_block into the_keys_of_an_entry: rename it, read `name`, and add the two kind checks and the check for no `id`. Keep its line, width and data_source checks. Add no second test. |  |  | drift |
| R-10 | plan-fit | should-fix | in-change | The new test the_name_of_a_world_in_the_list_of_the_worlds repeats a_client_over_a_transport_of_the_caller, which already lists the one world alpha/aria and asserts its name. | design.md > Reuse — "The test `the_name_of_a_world_in_the_list_of_the_worlds` follows the test `a_client_over_a_transport_of_the_caller`" | In task 3.1 and the Reuse section, name a_client_over_a_transport_of_the_caller, with its field renamed to `name`, as the test of the scenario `The name of a world in the list of the worlds`. Add no second test. |  |  | drift |
| R-11 | plan-approach | suggestion | in-change | The mitigation for a value under the wrong text field does not reach the text output of `block-list`. If the builder renames only `block.id` there, `block.name` still compiles and prints the name twice, and no test reads the kind in that output. | design.md > Risks / Trade-offs — "D3 changes each such struct in one commit, and one test reads both fields." | Let task 3.1 change the test `the_data_source_of_a_table` so that it looks for a line that starts with `1. main (output): `. |  | severity? should-fix 0.62 |  |
| R-12 | plan-approach | suggestion | in-change | The checks of tasks 2.1 and 2.2 fail on two proptest regression files that hold `BlockId` and `WorldId` in the comments that proptest wrote. No renamed type is in use there. | tasks.md > 2. The types — "Make sure that no file under `crates/` holds the text `BlockId`." | Limit both checks to the `*.rs` files, and list the two regression files in D10 as files that keep the old words. |  | severity? should-fix 0.75 |  |
| R-13 | plan-approach | suggestion | in-change | D10 keeps only the key `"id"` that mu reads from 1Password. mu also writes that key in the template of an item, so a hit there is in no list that task 6.1 allows. | design.md > D10: What keeps the word `id` — "The key `"id"` that mu reads from the output of the 1Password program." | Write in D10: the key `"id"` that mu reads from the 1Password program or writes to it. |  |  |  |
| R-14 | plan-approach | suggestion | in-change | The proposal says that the change edits the text about `mu world show` in the configuration guide. That text names no key of a script, and neither D11 nor a task changes it. | proposal.md > Documentation pages — "the row `mu.world` of the Lua table and the text about `mu world show`." | Drop the text about `mu world show` from the list of the proposal, or add to task 4.2 a sentence of the guide about the key `name` with a read check. |  |  |  |
| R-15 | plan-edges | suggestion | in-change | The filter of task 4.3 matches test names with `world` or `lua`, so it does not run the tests of the two origin scenarios that the task covers. Only `mise run check` of task 6.2 runs them. | tasks.md > 4. The printed keys and Lua — "-E 'test(world) \| test(lua)'`" | Add `\| test(origin)` to the filter of task 4.3, and name the test `a_script_sees_the_origin_of_a_handler_line` for the scenario of the handler. |  | severity? should-fix 0.72 |  |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-2 | blocker | accepted | The limit adds no behaviour that a scenario could state. Invariant I4 and decision D12 of design.md hold it, and the review of the changed files enforces it. The operator accepted the row on 2026-12-26. |  |
| R-4 | blocker | accepted | The spec rules keep the names of types and functions out of a spec. Decisions D1, D2, D5 and D8 of design.md and tasks 2.1, 2.2, 2.4, 3.2 and 6.1 produce the renames. The operator accepted the row on 2026-12-26. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 6ec38288a001b2f2381d93000601a342c7284f32 | 92282911774b57fc5e565839d5dfb4715825686b5a2b1bee062a07f7fb9c7557 | 53da0cb5a151 | changes-requested | 15 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.001 USD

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

- plan-approach: pap-9 and pap-10 exist because the envelope check asks for an unaddressed blocker for each intent part with no requirement and no read check. This review found no work that the plan leaves out for these parts. The controller can accept both with the cited decisions.
- plan-approach: Checked and correct at head: `.generate_json(false)` in crates/mu-proto/build.rs, the 61 Rust files that hold `WorldId`, the five structs of D8, the structs of D3, the list of the id types in D10, and no regression file for a module that gets a new name.
- plan-approach: The test of the scenario about a line from a handler has the name a_script_sees_the_origin_of_a_handler_line, in crates/mu-core/tests/scripts.rs.
- plan-approach: The lock file of the spike is spikes/Cargo.lock. Its entries for the mu crates match their manifests at head by a read. No build ran in this review.
- plan-edges: I1: No field of `portal.proto` changes its number or its type \| enforced at review alone, D4 \| boundary test none (ped-2)
- plan-edges: I2: An entry of the JSON document holds the name under `name`, the kind under `kind` and no `id` \| enforced at crates/mu-cli/src/layout_verb.rs \| boundary test `the_keys_of_an_entry`, whose blocks `main` and `notices` have a name that differs from the kind
- plan-edges: I3: `mu.world.id` and `mu.world.name` always hold the same text \| enforced at crates/mu-core/src/lua.rs \| boundary test `the_old_key_of_the_name_of_the_world` and `the_fields_of_the_world`
- plan-edges: I4: The change edits no format of stored data \| enforced at review of the list of the changed files \| boundary test none. The search found no serialized struct of a chosen name with a field `id`
- plan-edges: I5: `mu.world` holds exactly six keys \| enforced at crates/mu-core/src/lua.rs \| boundary test `the_keys_of_the_world_table`
- plan-edges: I6: No entry of `scripts` in `mu world show` holds the key `id` \| enforced at crates/mu-cli/src/world.rs \| boundary test `the_run_order_and_the_sources`, as task 4.2 changes it
- plan-edges: I7: The text output of `mu layout block-list` never changes \| enforced at crates/mu-cli/src/layout_verb.rs \| boundary test none for the kind (ped-1)
- plan-edges: I8: No identifier says id for a chosen name \| enforced at the search of task 6.1, which misses some names \| boundary test none (ped-3)
- plan-edges: Task 4.3 does not name two unit tests of crates/mu-core/src/lua.rs that assert the exact keys: `the_world_table_holds_its_five_fields` and `the_login_of_a_world_with_none_is_nil`. Its command runs them, so they fail until they change. The first name is wrong for six keys.
- plan-edges: No enforcement script exists for an invariant of this change, so no probe ran. The search patterns of task 6.1 ran against the checkout.
- plan-fit: The new type and field names of D1, D2 and D8 collide with no existing item that a search of crates/ found. check_names exists in crates/mu-server/src/migrate.rs for migration step names, in another crate and with another subject.
- plan-fit: The other Reuse rows match their patterns: the API test of DescribeLayout, the old-key Lua test and the change note from changie new. The change adds no dependency and writes nothing a library provides.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: The API says name for a name that a person chose"],"The schema of the API SHALL hold the name of a world and the name of a block in a field with the name `name`, or in a field with the name of its thing, such as `world`."] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  | severity? should-fix 0.68 | The first sentence of the new API requirement is false after the change: the fields `Rename.from`, `Rename.to`, `hide` and `key` hold the name of a block or a world under neither `name` nor the word of the thing, and D4 renames only five other fields. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"No stored data changes"] | accepted | ticket: none; reason: The limit adds no behaviour that a scenario could state. Invariant I4 and decision D12 of design.md hold it, and the review of the changed files enforces it. The operator accepted the row on 2026-12-26. |  | operator override |  | No requirement and no read check carries the limit that no stored data changes. Invariant I4 and D12 state it, and review of the list of the changed files enforces it. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"Two change notes that are not released yet say \\"id\\" for the name of a world. They get the word \\"name\\"."] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | No read check carries the item about the two older change notes: task 5.2 verifies them only with `mise run lint:changes`, which does not judge the word. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The types become `WorldName` and `BlockName`, with their modules, their error types and the variables that hold them"] | accepted | ticket: none; reason: The spec rules keep the names of types and functions out of a spec. Decisions D1, D2, D5 and D8 of design.md and tasks 2.1, 2.2, 2.4, 3.2 and 6.1 produce the renames. The operator accepted the row on 2026-12-26. |  | operator override |  | No requirement and no read check carries the renames inside the code. Decisions D1, D2, D5 and D8 and tasks 2.1, 2.2, 2.4, 3.2 and 6.1 do produce them, so this row marks a missing carrier and no missing work. |
| R-5 | 1 | 1 | should-fix | in-change | next-change | ["path","spikes/native-log/src/bin/nlog.rs",121] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | The spike also reads the API field `World.id`, which the plan does not know: task 2.3 builds the spike one time, and then task 3.1 renames the field and breaks that build with no check that shows it. |
| R-6 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D1: One table of rules gives each new name"],"Enforced by: the compiler for each type, field, function, constant, macro and variant."] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | pap-4: D1 says that the compiler enforces the new name of each function, but a function with its old name still compiles. The searches of task 6.1 match `id` only as a whole word or after six fixed prefixes, so they miss `id_of`, `run_ids`, `model_ids`, `script_ids_of_type` and test names such as `a_bad_id_is_a_usage_error`.; ped-3: D1 names the compiler as the enforcement for functions and constants, but the compiler accepts one that nobody renamed. The search of task 6.1 misses names with `id` inside, such as `SCRIPT_ID_MAX`, `id_of` and `run_ids`, and `## Not covered` lists only variables, parameters and comments. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"The text output of `mu layout block-list` without `--json` does not change."] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | The proposal guarantees that the text output of `mu layout block-list` does not change, but no test reads the kind in that output. After the rename, a leftover `block.name` in the text branch still compiles and prints the name for the kind: `1. main (main)`. |
| R-8 | 1 | 1 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","Invariants"],"Test: none: review alone, with the command of D4."] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  | scope? in-change 0.86 | Invariant I1 has no test, and the planned tests cannot see its worst break. If the schema gets `kind = 1` and `name = 2`, the client and the server of one build still agree and both tests of D3 pass, but a client of an older build shows the kind as the name. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["tasks.md","4. The printed keys and Lua"],"Add the test `the_keys_of_an_entry` to `crates/mu-cli/tests/layout.rs`, and change the test `describe_gives_each_block` so that it reads the key `name`."] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | Task 4.1 adds the_keys_of_an_entry beside describe_gives_each_block, which has the same layout file, the same command and the same assertion on the five block names. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The test `the_name_of_a_world_in_the_list_of_the_worlds` follows the test `a_client_over_a_transport_of_the_caller`"] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | The new test the_name_of_a_world_in_the_list_of_the_worlds repeats a_client_over_a_transport_of_the_caller, which already lists the one world alpha/aria and asserts its name. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"D3 changes each such struct in one commit, and one test reads both fields."] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  | severity? should-fix 0.62 | The mitigation for a value under the wrong text field does not reach the text output of `block-list`. If the builder renames only `block.id` there, `block.name` still compiles and prints the name twice, and no test reads the kind in that output. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","2. The types"],"Make sure that no file under `crates/` holds the text `BlockId`."] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  | severity? should-fix 0.75 | The checks of tasks 2.1 and 2.2 fail on two proptest regression files that hold `BlockId` and `WorldId` in the comments that proptest wrote. No renamed type is in use there. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D10: What keeps the word `id`"],"The key `\\"id\\"` that mu reads from the output of the 1Password program."] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | D10 keeps only the key `"id"` that mu reads from 1Password. mu also writes that key in the template of an item, so a hit there is in no list that task 6.1 allows. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","Documentation pages"],"the row `mu.world` of the Lua table and the text about `mu world show`."] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | The proposal says that the change edits the text about `mu world show` in the configuration guide. That text names no key of a script, and neither D11 nor a task changes it. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","4. The printed keys and Lua"],"-E 'test(world) \| test(lua)'`"] | fixed | a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  | severity? should-fix 0.72 | The filter of task 4.3 matches test names with `world` or `lua`, so it does not run the tests of the two origin scenarios that the task covers. Only `mise run check` of task 6.2 runs them. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/name-in-code/.openspec.yaml | 065b38996b4d5d726110a66662ebf6bf805b448d |  |
| openspec/changes/name-in-code/clarify.md | f7433afb09ca25ca0f66f6d39f612852afb374c9 |  |
| openspec/changes/name-in-code/design.md | ff71f138cf4615f29edae88eb7e0bf7cb8691b01 |  |
| openspec/changes/name-in-code/explore.md | 62a0818646ac24b03467ddae1f8a4c52a30c3251 |  |
| openspec/changes/name-in-code/proposal.md | dc7855f61e4038defc69dfa38f6d6854e2864bd8 |  |
| openspec/changes/name-in-code/specs/config-store/spec.md | 869d8c2d194ee8df7cac549f4b74cea3283d6f9f |  |
| openspec/changes/name-in-code/specs/ids-and-names/spec.md | cea35f800f15ba140154e80275ab5799f8779f85 |  |
| openspec/changes/name-in-code/specs/lua-scripts/spec.md | bbe0f7d139ac72f15ccce64a69638421a3a5b00d |  |
| openspec/changes/name-in-code/specs/world-config/spec.md | 5406e34471af47ba7e52e1459ce37fe237770545 |  |
| openspec/changes/name-in-code/tasks.md | sha256:e54cc2a02c6195a3146c081dad5ed703f9200e836cd2db37de0510895cff3354 |  |
