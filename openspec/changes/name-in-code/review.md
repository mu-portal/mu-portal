---
verdict: approve
phase: plan
reviewed_at: 2026-12-27T01:18:03+00:00
head: 348a7f6bd75019fbd7f9f98e389b62377d078b18
round: 2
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
| 2 | plan | check | 348a7f6bd75019fbd7f9f98e389b62377d078b18 | 968c3e2257a11145aa6de51f95f99ec2c293809fefacb9009696ad302eea820c | 4c5fdbdcc323 | approve | 0 | 0 | 0 | 0 |  |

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
| openspec/changes/name-in-code/design.md | 11803449cdbaf9eeaceca65e2d2e3d55ee63b167 |  |
| openspec/changes/name-in-code/explore.md | 62a0818646ac24b03467ddae1f8a4c52a30c3251 |  |
| openspec/changes/name-in-code/proposal.md | b62ec059df585fd9f280cbb71694bf1bdead472a |  |
| openspec/changes/name-in-code/specs/config-store/spec.md | 869d8c2d194ee8df7cac549f4b74cea3283d6f9f |  |
| openspec/changes/name-in-code/specs/ids-and-names/spec.md | ea80d01d715786d4ee6db0f767ac19ec2ecc1dd4 |  |
| openspec/changes/name-in-code/specs/lua-scripts/spec.md | bbe0f7d139ac72f15ccce64a69638421a3a5b00d |  |
| openspec/changes/name-in-code/specs/world-config/spec.md | 5406e34471af47ba7e52e1459ce37fe237770545 |  |
| openspec/changes/name-in-code/tasks.md | sha256:f58ca514f769e6ffd2e5ee5e840c19158d02361b5ed2557242e09d570e660a22 |  |
