---
verdict: approve
phase: implementation
reviewed_at: 2026-12-27T03:00:58+00:00
head: 9d5269e246f2c37df6e6f900909dba6745282417
round: 4
next_id: 16
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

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
| 3 | implementation | pass | 16d9fe95f00875324e9ec1aa26fd85215054fe0e | ff18aca31186588725d468ed67f3656450e2d9801a52af5ce1123b184740c425 | 4c5fdbdcc323 | approve | 0 | 0 | 0 | 13 |  |
| 4 | implementation | pass | 9d5269e246f2c37df6e6f900909dba6745282417 | ff18aca31186588725d468ed67f3656450e2d9801a52af5ce1123b184740c425 | 4c5fdbdcc323 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The JSON of a layout holds the name and the kind of each block | MET | crates/mu-cli/src/layout_verb.rs:550 — ""name": block.name,"; crates/mu-cli/src/layout_verb.rs:551 — ""kind": block.kind,"; crates/mu-server/src/service.rs:1434 — "name: block.name.to_string(),"; crates/mu-config/src/layout/solve.rs:669 — "kind: step.kind.name(),"; crates/mu-cli/tests/layout.rs:1460 — "assert_eq!(names, ["main", "tabs", "editor", "statusline", "notices"]);"; crates/mu-cli/tests/layout.rs:1462 — "blocks.iter().all(\|block\| block.get("id").is_none()),"; crates/mu-cli/tests/layout.rs:1472 — "(of("main")["kind"].as_str(), of("notices")["kind"].as_str())," |  | 4 |
| The API says name for a name that a person chose | MET | crates/mu-proto/proto/mu/v1/portal.proto:278 — "string name = 1;"; crates/mu-proto/proto/mu/v1/portal.proto:500 — "string name = 1;"; crates/mu-proto/proto/mu/v1/portal.proto:581 — "string name = 1;"; crates/mu-proto/proto/mu/v1/portal.proto:583 — "string kind = 2;"; crates/mu-proto/proto/mu/v1/portal.proto:676 — "string name = 1;"; crates/mu-server/src/convert.rs:87 — "name: world.to_string(),"; crates/mu-server/src/service.rs:1434 — "name: block.name.to_string(),"; crates/mu-server/src/service.rs:1435 — "kind: block.kind.to_owned(),"; crates/mu-server/src/service.rs:919 — "Change::sized(block_name(&size.name)?, &size.size).map_err(\|error\| refused(&error))"; crates/mu-server/src/service.rs:949 — "Ok(Change::Output(block_name(&output.name)?, change))"; crates/mu-cli/tests/client_library.rs:132 — "(vec!["alpha/aria"], 1)"; crates/mu-cli/tests/layout.rs:1682 — "assert_eq!(kinds, ["output"]);"; crates/mu-proto/src/lib.rs:78 — "(block.name, block.kind, world.name, output.name, size.name)," |  | 4 |
| A script knows its world and the origin of a line | MET | crates/mu-core/src/lua.rs:865 — "world_table.set("name", world.name.as_str())?;"; crates/mu-core/src/lua.rs:867 — "world_table.set("id", world.name.as_str())?;"; crates/mu-core/src/lua.rs:871 — "world_table.set("login", world.login.as_ref().map(crate::world::Login::name))?;"; crates/mu-core/src/lua.rs:172 — "Self::Input(line) => function.call::<Value>((text, line.origin.name())),"; crates/mu-cli/tests/world_input.rs:210 — "assert_eq!(text, "alpha/aria\|alpha\|aria\|pennmush,tinymux\|Aria\\n");"; crates/mu-cli/tests/world_input.rs:216 — "assert_eq!(clean(&input(&config, &["x"])), "alpha/aria\\n");"; crates/mu-cli/tests/world_input.rs:222 — "assert_eq!(clean(&input(&config, &["x"])), "nil\\n");"; crates/mu-cli/tests/world_input.rs:234 — "assert_eq!(clean(&output), "character,game,id,login,name,types\\n");"; crates/mu-cli/tests/world_input.rs:241 — ""player\\n""; crates/mu-core/tests/scripts.rs:1192 — "assert_eq!(game.wait_for_lines(2).await[1], "script");"; crates/mu-core/src/lua.rs:1524 — "assert_eq!(host.run(line, &mut Vec::new()), change(origin.name()));" |  | 4 |
| Show lists the scripts of a world in their run order | MET | crates/mu-cli/src/world.rs:695 — "let entry = toml::Table::from_iter([("name".to_owned(), script.name.clone().into())]);"; crates/mu-cli/src/world.rs:593 — "for script in &world.scripts {"; crates/mu-cli/src/world.rs:708 — "Ok(format!("\\n# {origin}\\n{body}"))"; crates/mu-core/src/world/resolve.rs:567 — ".sort_by(\|(a_rank, a), (b_rank, b)\| a_rank.cmp(b_rank).then_with(\|\| name(a).cmp(&name(b))));"; crates/mu-core/src/world/layer.rs:57 — "Self::BuiltIn(name) => write!(f, "built-in {name}"),"; crates/mu-cli/tests/world_config.rs:1941 — "["c", "g", "o", "t", "mux-emit", "mux-page", "mux-whisper"]"; crates/mu-cli/tests/world_config.rs:1947 — "assert!(entry.contains("# scripts/games/alpha/g.lua"), "{entry}");"; crates/mu-cli/tests/world_config.rs:1951 — "scripts.iter().all(\|script\| script.get("id").is_none()),"; crates/mu-cli/tests/world_config.rs:2070 — "("mux-emit".to_owned(), source.clone())," |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The keys of an entry | crates/mu-cli/tests/layout.rs: describe_gives_each_block | covered | pass | 4 |
| The name of a world in the list of the worlds | crates/mu-cli/tests/client_library.rs: a_client_over_a_transport_of_the_caller | covered | pass | 4 |
| The name and the kind of a block of a layout | crates/mu-cli/tests/layout.rs: the_name_and_the_kind_of_a_block_of_a_layout | covered | pass | 4 |
| The fields of the world | crates/mu-cli/tests/world_input.rs: the_fields_of_the_world | covered | pass | 4 |
| The old key of the name of the world | crates/mu-cli/tests/world_input.rs: the_old_key_of_the_name_of_the_world | covered | pass | 4 |
| A world with no login | crates/mu-cli/tests/world_input.rs: a_world_with_no_login | covered | pass | 4 |
| The keys of the world table | crates/mu-cli/tests/world_input.rs: the_keys_of_the_world_table | covered | pass | 4 |
| The origin of a line from a client | crates/mu-cli/tests/world_input.rs: the_origin_of_a_line_from_a_client | covered | pass | 4 |
| The origin of a line from a handler | crates/mu-core/tests/scripts.rs: a_script_sees_the_origin_of_a_handler_line | covered | pass | 4 |
| The run order and the sources | crates/mu-cli/tests/world_config.rs: the_run_order_and_the_sources | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `git merge-base --is-ancestor origin/main HEAD` (round 4)
- exit 0: `cargo nextest run -p mu-config -p mu-model -p mu-tui --locked` (round 4)
- exit 0: `cargo nextest run -p mu-config -p mu-core -p mu-server --locked` (round 4)
- exit 0: `cargo build --manifest-path spikes/native-log/Cargo.toml --locked` (round 4)
- exit 0: `cargo nextest run -p mu-core --locked` (round 4)
- exit 0: `cargo nextest run -p mu-proto --locked && cargo nextest run -p mu-cli --test client_library --test layout --locked && cargo build --manifest-path spikes/native-log/Cargo.toml --locked` (round 4)
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked` (round 4)
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(world) | test(lua) | test(origin)'` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `cargo clippy --workspace --all-targets --locked -- -D warnings` (round 4)
- exit 0: `mise run check && mise run docs:check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_client_over_a_transport_of_the_caller)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=describe_gives_each_block)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_name_and_the_kind_of_a_block_of_a_layout)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_run_order_and_the_sources)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_world_with_no_login)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_fields_of_the_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_keys_of_the_world_table)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_old_key_of_the_name_of_the_world)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_origin_of_a_line_from_a_client)'` (round 4)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_script_sees_the_origin_of_a_handler_line)'` (round 4)

## Dropped

None.

## Lens notes

- verify: The read checks of tasks 2.3, 4.1, 4.3, 5.1 and 5.2 hold: each named document makes its statement at head.
- verify: I4 says that the change edits no file such as crates/mu-core/src/journal/migrate.rs, but the diff does touch that file. The hits there are the import and one map type with the new name WorldName, and no table or key of the format changed.
- verify: The tests outside this requirement were sampled, not read one by one. The samples in update.rs, worlds.rs, seen.rs, world_config.rs, world_input.rs and client_library.rs hold real assertions on the output of the code.
- verify: The wait of describe_gives_each_block holds: the server writes its serving line after UnixListener::bind, so the socket takes the connection of the verb.
- verify: This agent has no git command, so it did not read the diff of portal.proto against origin/main. I1 rests on the field numbers at head and on the passing test the_renamed_fields_keep_their_numbers, which decodes fixed bytes for the five renamed fields.
- verify: The renames of the line rules, the scripts, the Lua table and the output of mu world show were read only through searches for leftover ids. The other batches grade their requirements.
- verify: This batch read lua.rs, world_input.rs, the test of the handler origin in scripts.rs with its helpers, and the row `mu.world` of guides/configuration.md. The other batches hold the rest of the diff.
- verify: The unit tests the_world_table_holds_its_six_fields and each_origin_reaches_the_function of crates/mu-core/src/lua.rs also check the six keys and the three origins, `system` included.
- verify: This batch read the code and the tests of its one requirement, and D6 and D8 where they touch the scripts and the rules. The read checks belong to batch 1, and the other requirements and their decisions to batches 1 to 3.
- verify: In the test accumulation_matches_a_model of crates/mu-core/src/world/resolve.rs, lines 1240 to 1248 call the name of a rule script_name. The result of the test is right.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: The API says name for a name that a person chose"],"The schema of the API SHALL hold the name of a world and the name of a block in a field with the name `name`, or in a field with the name of its thing, such as `world`."] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  | severity? should-fix 0.68 | The first sentence of the new API requirement is false after the change: the fields `Rename.from`, `Rename.to`, `hide` and `key` hold the name of a block or a world under neither `name` nor the word of the thing, and D4 renames only five other fields. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"No stored data changes"] | accepted | ticket: none; reason: The limit adds no behaviour that a scenario could state. Invariant I4 and decision D12 of design.md hold it, and the review of the changed files enforces it. The operator accepted the row on 2026-12-26. |  | operator override |  | No requirement and no read check carries the limit that no stored data changes. Invariant I4 and D12 state it, and review of the list of the changed files enforces it. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"Two change notes that are not released yet say \\"id\\" for the name of a world. They get the word \\"name\\"."] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | No read check carries the item about the two older change notes: task 5.2 verifies them only with `mise run lint:changes`, which does not judge the word. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The types become `WorldName` and `BlockName`, with their modules, their error types and the variables that hold them"] | accepted | ticket: none; reason: The spec rules keep the names of types and functions out of a spec. Decisions D1, D2, D5 and D8 of design.md and tasks 2.1, 2.2, 2.4, 3.2 and 6.1 produce the renames. The operator accepted the row on 2026-12-26. |  | operator override |  | No requirement and no read check carries the renames inside the code. Decisions D1, D2, D5 and D8 and tasks 2.1, 2.2, 2.4, 3.2 and 6.1 do produce them, so this row marks a missing carrier and no missing work. |
| R-5 | 1 | 3 | should-fix | in-change | next-change | ["path","spikes/native-log/src/bin/nlog.rs",121] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | The spike also reads the API field `World.id`, which the plan does not know: task 2.3 builds the spike one time, and then task 3.1 renames the field and breaks that build with no check that shows it. |
| R-6 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["design.md","D1: One table of rules gives each new name"],"Enforced by: the compiler for each type, field, function, constant, macro and variant."] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | pap-4: D1 says that the compiler enforces the new name of each function, but a function with its old name still compiles. The searches of task 6.1 match `id` only as a whole word or after six fixed prefixes, so they miss `id_of`, `run_ids`, `model_ids`, `script_ids_of_type` and test names such as `a_bad_id_is_a_usage_error`.; ped-3: D1 names the compiler as the enforcement for functions and constants, but the compiler accepts one that nobody renamed. The search of task 6.1 misses names with `id` inside, such as `SCRIPT_ID_MAX`, `id_of` and `run_ids`, and `## Not covered` lists only variables, parameters and comments. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"The text output of `mu layout block-list` without `--json` does not change."] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | The proposal guarantees that the text output of `mu layout block-list` does not change, but no test reads the kind in that output. After the rename, a leftover `block.name` in the text branch still compiles and prints the name for the kind: `1. main (main)`. |
| R-8 | 1 | 3 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","Invariants"],"Test: none: review alone, with the command of D4."] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  | scope? in-change 0.86 | Invariant I1 has no test, and the planned tests cannot see its worst break. If the schema gets `kind = 1` and `name = 2`, the client and the server of one build still agree and both tests of D3 pass, but a client of an older build shows the kind as the name. |
| R-9 | 1 | 3 | should-fix | in-change | drift | ["artifact",["tasks.md","4. The printed keys and Lua"],"Add the test `the_keys_of_an_entry` to `crates/mu-cli/tests/layout.rs`, and change the test `describe_gives_each_block` so that it reads the key `name`."] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | Task 4.1 adds the_keys_of_an_entry beside describe_gives_each_block, which has the same layout file, the same command and the same assertion on the five block names. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The test `the_name_of_a_world_in_the_list_of_the_worlds` follows the test `a_client_over_a_transport_of_the_caller`"] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | The new test the_name_of_a_world_in_the_list_of_the_worlds repeats a_client_over_a_transport_of_the_caller, which already lists the one world alpha/aria and asserts its name. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"D3 changes each such struct in one commit, and one test reads both fields."] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  | severity? should-fix 0.62 | The mitigation for a value under the wrong text field does not reach the text output of `block-list`. If the builder renames only `block.id` there, `block.name` still compiles and prints the name twice, and no test reads the kind in that output. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["tasks.md","2. The types"],"Make sure that no file under `crates/` holds the text `BlockId`."] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  | severity? should-fix 0.75 | The checks of tasks 2.1 and 2.2 fail on two proptest regression files that hold `BlockId` and `WorldId` in the comments that proptest wrote. No renamed type is in use there. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D10: What keeps the word `id`"],"The key `\\"id\\"` that mu reads from the output of the 1Password program."] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | D10 keeps only the key `"id"` that mu reads from 1Password. mu also writes that key in the template of an item, so a hit there is in no list that task 6.1 allows. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["proposal.md","Documentation pages"],"the row `mu.world` of the Lua table and the text about `mu world show`."] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  |  | The proposal says that the change edits the text about `mu world show` in the configuration guide. That text names no key of a script, and neither D11 nor a task changes it. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["tasks.md","4. The printed keys and Lua"],"-E 'test(world) \| test(lua)'`"] | resolved | resolved in round 3 from fixed a95d53a921e37d93756b36ea4e6778da1791f5c1 | 1 |  | severity? should-fix 0.72 | The filter of task 4.3 matches test names with `world` or `lua`, so it does not run the tests of the two origin scenarios that the task covers. Only `mise run check` of task 6.2 runs them. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261226-203818.788.yaml | d295120c9dd60ecc7ef5931308fd96d9df189f02 | sha256:c214b5a331a865eba0c6711624c76fa0c6744da35b4342df96a4b04b42e05e81 |
| crates/mu-cli/src/layout_verb.rs | 37a62207cb9587f035b049320f505b1cb82a6d10 | sha256:2755576a1b93b279c8d7bb30f7e367287d0cac971deed0b60e0ab8dc63cb10ed |
| crates/mu-cli/src/restart.rs | 8c8ca977622e38e964e87b00ea5c5f9ef3385d9d | sha256:70e31b4402648d3210f1f783223de0b692a0aed38026a87cc1b2b088f646ceeb |
| crates/mu-cli/src/server.rs | b6602ce58ef9b62b4b843ef7c2dd87a012a1036d | sha256:42162175dafafccd142c9861a88cfd9d98a95f8482ee9dcb0cd5da705bf9fc44 |
| crates/mu-cli/src/world.rs | dbf2afbb4a56be6da89296465991c07ff8e4b215 | sha256:f6beb1b45a9480bac72f866498dc36778ececac1747d09fa5431ebdd57888ae8 |
| crates/mu-cli/src/world_import.rs | 6a387d7dc2cd6388e7fe2f98e8179159e63cc4fd | sha256:cfe9b6a0186795dc7f274e3d42c2ef02058fe0720f3b127c7e5c4c9da97587ad |
| crates/mu-cli/tests/client.rs | 7d35856672270593fe9098339e316e4d3b5dc9e8 | sha256:ad159dce7005d14872266e8206c3d6c04b4c1128f7c1b1fb1a48d4f0aa47958f |
| crates/mu-cli/tests/client_library.rs | 6cb1636e8b084fb1749c3d015064c72870ee43ad | sha256:e4469d122efa343fdad864d7798a977b1b4137ca79850404e0d6722c1b9f308a |
| crates/mu-cli/tests/config_store.rs | 53fa5e73c3f0c275940a962ef5402604043a9255 | sha256:8f96b8dec097d7db675298222a650993c0612e2283f7f5350131cf6326e2f633 |
| crates/mu-cli/tests/connection.rs | 3f7b53db5ad51a3ad9096d75b2c06e18eae4965a | sha256:36c94fc0451ea0c394e8d4da44592c5fa5d689b210785344a411907c7b9a5c72 |
| crates/mu-cli/tests/journal.rs | 3223c90d71bfb7363e03025a6ef2955718dab02a | sha256:9cf2bf2834fcc00de3daf3b798baeed27a01384bad69544e0a1963b136f8dd63 |
| crates/mu-cli/tests/journal_backup.rs | c114a5cf0de3ffae40a8e8d1ea0ef9c2c2354233 | sha256:bb54f3a08cdbfbbcebd0b4b5b0a21ef71ea778fd902f92aeec56261521bd418a |
| crates/mu-cli/tests/journal_migration.rs | c0b3fac52629837712104d84c53bcb19294737be | sha256:1848a66066d0cbc9df1ecbc7dcc94c4e3325b78d0c2a4bc15e17c5bdd1a00046 |
| crates/mu-cli/tests/layout.rs | f8fc51e6806c935f04560c12e2a35ef9d307a2dd | sha256:a3ba46afe6a9e4a87a4d4a75817647caf82fcfd8167f2196f95c16b8566bd8f9 |
| crates/mu-cli/tests/script_watch.rs | 93721a40e7b9781fdf2d67e482bb189b99d33015 | sha256:a899c8ea40d6c4c58df80b3b46ca2bd7187de67a0083ce89bbe73ca9a7b7563e |
| crates/mu-cli/tests/server.rs | 6cda6385a3d47f57f06eac34b59649f4b59dbc94 | sha256:5f4a4b9675e0c43f6494b8073bd31eb127e44b232e4dc308d22ccb73f35e51ec |
| crates/mu-cli/tests/server_control.rs | 44c6dcb7b369ec86b4c524092d9bda8e91a7cc71 | sha256:7af935662a8cb62f78a31bec22b657d08d9e89e97d55e62a1b685440ea6ca5dd |
| crates/mu-cli/tests/support/mod.rs | c4acf219f491b179d37703ea3577e012cb802a91 | sha256:f0ba466e6d8408ce9752fb2d88dfd790cf77843f7b754aaa3d91be2eabfa0b5e |
| crates/mu-cli/tests/support/old_journal.rs | 60ff58d97416c365de04e09c5d88c44257079c5d | sha256:550206e8e485d06bc77f274bed6b5344bd1796f9848e2fba9cae7b6e37717743 |
| crates/mu-cli/tests/support/process.rs | 6d5fe2489c305f98a391500453dfca12f13af836 | sha256:786b7c6983709b4e3ee248c16ce2673308a972eb583efff371bfa9a27407d96e |
| crates/mu-cli/tests/telemetry_engine.rs | 74091c5e0c300efd628bdaa43948b07d44c5aa16 | sha256:96c47826d5229c8eed98a406884e57f5281bd5f70cfa398f60e51d9771f24d32 |
| crates/mu-cli/tests/tls.rs | 6779c19e04c8a21cecaac644a10ddd82bdc501b7 | sha256:36c94fc0451ea0c394e8d4da44592c5fa5d689b210785344a411907c7b9a5c72 |
| crates/mu-cli/tests/world_config.rs | d60b2db2d13cd612439bb7e8ef67addabf1607ad | sha256:523f91ef7ab84a60cb0657bd2fd89c57d1e0b855234b2a70c5f4fddf405f1d3d |
| crates/mu-cli/tests/world_edit.rs | 83b220bc2003b0a0818ed4b84a88eeea719ed736 | sha256:0639c289f35e132091342e311256c4f5719c5ad91bf02c1e58c68a450b317fe9 |
| crates/mu-cli/tests/world_import.rs | c72b1a1cc5fae852d2fcf2e954d5e3db0a871ed7 | sha256:5a5e88ff48549d09f5bd6abd4069f84eb1f8ea415680862f38444a36e894f7be |
| crates/mu-cli/tests/world_input.rs | 41f85b8066a2537e6c3ee93137b0c6ef2313864f | sha256:70c749036288f5d858138b57b80678c00b31819895ea47385509b1fcdcb4e5d8 |
| crates/mu-cli/tests/world_reload.rs | 9ebe7c87457cbf2b82bdbdfbd9ff68cc9f92935f | sha256:201766eb1ac3ef396a9036cc9ec896a0c3c2334e8234a53fbaa38e04d3f67890 |
| crates/mu-cli/tests/world_rename.rs | db4c28e936abbf2a12972c9c14aa4fbee19f9626 | sha256:f09c3d56875531e4be9aa1b9d754cdd5bc3fab54f4e6156ff95a28842ed22633 |
| crates/mu-cli/tests/worlds.rs | b1da0b7b9f970fbe41dd0038754b2d7bad3b792a | sha256:b49724a8c269730cf6d3d848fef70ea7dcf6ee90eb33e7d6192b77af91e9f79f |
| crates/mu-client/src/client.rs | 46213001819e92170d43421a182148618f2eb0b1 | sha256:eb7dc66bb567846014b9e3c084fb37b24fdcbc01dac4f93c5cc10f8e7bce906f |
| crates/mu-config/src/label.rs | 155c7fdd76682039b58ef268b013d29e3645a52a | sha256:bf9f5495efe344bea5ac650fc7930e9ee98d9000d04c639d47344ebec9abdbfe |
| crates/mu-config/src/layer.rs | 76f1faa69e0dc6e0889b5aa38f0ddf2fd2f1ef86 | sha256:a2e76bcae9c9dfea37852ee7efc87bf7bc1a11b7ac18b89070d54c06abd9955d |
| crates/mu-config/src/layout/block.rs | 96b6ebba35eea38572c77f02b81e32be2ec4347f | sha256:cf19dc84f27cc99a8c0a9414a3a1bdaa8751d6bf88038f134347348c3c8a0c9a |
| crates/mu-config/src/layout/builtin.rs | 237d58d4ea0b68c3a15b3ae889aabc92c2a04fe2 | sha256:ba52ab2fd6eae41f27c1ba6a061cc6999db0b0d3cf79cbb715b846c89fbf63b7 |
| crates/mu-config/src/layout/change.rs | 8901a32509f4193f78534c44a597de174fe12eea | sha256:cd2c95e2ea11ba767c04b7d02f873ab07d26876067f2fc84a85fa779ae6d0461 |
| crates/mu-config/src/layout/mod.rs | 5b43435f09c22de30c0b6aec61c68db659a3b6f1 | sha256:0e2265d80ddcbba36eb4c8673061dfcdf2524222e2507a1266d788c1c8fb7062 |
| crates/mu-config/src/layout/parse.rs | 1374fc2507035e78e23a3a98a07252bda5ffecc1 | sha256:c337466fa331c4ed56c83e82353d2429e7f1a8bf21c4ba6bc510dfb768493576 |
| crates/mu-config/src/layout/solve.rs | 87f2373feb7163363acc7cf81200788ca9a8c836 | sha256:ad7f3a095a65855c25fb3792cba770779bb6e573e3b2b452d5ef2d7067a32d73 |
| crates/mu-config/src/layout/step.rs | 036cf2ea42dea17604b330e369792523497f243d | sha256:0391143a402e8b4b51a8bbc962700ab4903387a577dfc2d388404c3db8ce6108 |
| crates/mu-config/src/layout/table.rs | 486e60479a86a108b375e0c7b07503e1f215de7f | sha256:a0959fb84d86db85b07b6c160cb609a7d805803687b45cd114985bd7280294eb |
| crates/mu-config/src/layout/tree.rs | 892ab7d3917105c93ccb40b93292f6bee3f3763f | sha256:30e4a7887acdae0d6fd8d8518f2baf06d148c61c3f56cff40afea8d2fdb85f69 |
| crates/mu-config/src/layout/write.rs | c6664a7f33991860f8a58a6cabe5223a3a63f3a1 | sha256:1ce154a4b0d864e6a828d11bf3e70ade6ce4fb43e88e668224491f265594104d |
| crates/mu-config/src/lib.rs | a51b39355eb69cef41e7a2b38d081ee8a5515b13 | sha256:9c74cf3aee3b4a76564eacacbe26167cbb4ba6fe1a4513c964b9361b73e80e9a |
| crates/mu-config/src/stream.rs | 53bb6c919d16958a2fa8abdb1e325003c1286856 | sha256:5294afc60a9ecb13478376f6ded218e7dccfd2af704227ec941ecffcd0eb7369 |
| crates/mu-config/src/world_id.rs | absent | sha256:ded51c2595c7d179bb6523237ffceb98ef177999e718cea8a3430cd48ce87c13 |
| crates/mu-config/src/world_name.rs | 7d7bd1ef091bcce26bcda4d990de12a9c8bfe166 | sha256:947bec9c6c09f2d1ad965d7d3adbaa0a9be1875a2a147f0971082226bd6c205a |
| crates/mu-config/tests/layer.rs | eb382d644b868393d247ac77c2e93826e59a84af | sha256:e91c3e83a0238092ec7ffcbd74b7a3c12dd50d296b1d192b02898c71fba0c6b8 |
| crates/mu-config/tests/layout.rs | d27602ca0a413cb87403d00698d88fccbf6b5eaf | sha256:0351014f359d1e29d3e2f8b9f5a6a19fd59b1d413bba6cca42c266ad9a85fea0 |
| crates/mu-config/tests/names.rs | f0f780f0d1ffbb0433f1555f796fc3c7161420c6 | sha256:95ea7c0f1b36de0f302484b7f760b36c852383b9d4da323aeee8e6be3be0637a |
| crates/mu-config/tests/rename.rs | f1dd316654ed323f5eb36a50271a04eb835ca771 | sha256:1606bc1f015c61b6c72ccbca3480f2d7bb838b2059cc6485fbf77ac8a881572e |
| crates/mu-config/tests/stream.rs | 1783005f9980364e9f0cde0c097273382f1fa8ec | sha256:f4c0596b980b3e58f2fa46e7b45d9615354d7473867a9af1c85cac334ebddc6c |
| crates/mu-config/tests/support/mod.rs | 2326973f476c633efff9b63a3bc28e480b83e59a | sha256:59b294adb135c4b358490b28a3fd54c4cdc075ab3d1531911c8bca6a0ea7ff13 |
| crates/mu-core/examples/ic_search_cost.rs | ccf662b76f04a2d06d6fdebaac4b834ee1fba88c | sha256:00f517722c036746b9bc106c2e1d560c3623a41341ca9c03051800b0ea7afb03 |
| crates/mu-core/src/command.rs | ebed7fb5210322e6f6675baf6adc0967a9ebfe0a | sha256:f675f8778acdbcc306604d954a8b9f1ae1ee8859370a7ff534a2d17df2a5bbe9 |
| crates/mu-core/src/error.rs | 8a7fdeed488ec9c65e9cba3d578bc821a76fdc61 | sha256:9e81da47a5a1b0e770207d744eabbe57a8cbdad5e52c7a46139bcfb71d0e4eac |
| crates/mu-core/src/event.rs | c4a64c91464257dbc4e5b7de83c8460d13a26163 | sha256:1424246d559e8c4b5bbf67dc05d4c8fc40c99b72ecfbeab73f2b8359360a33ea |
| crates/mu-core/src/id.rs | absent | sha256:c5a21989899cfe6bdf743516ef47cc1b0e4214968b166522802b8d27d2563adf |
| crates/mu-core/src/import/beipmu.rs | 2bdf3d4e7e8948ffa397f630e4a1c6e4953f3d2c | sha256:b0d08012bdb574ff83f3bf74977cd9a940340caac621d29d41f3c3107c4c4430 |
| crates/mu-core/src/import/beipmu/tests.rs | 957378cdfc9c1c43da34cdaee491d02e24630b6c | sha256:6a3435c1ecddda15726f9edf8f672298107e2e5188c83b43303d053591e8cc49 |
| crates/mu-core/src/import/mod.rs | 019cfb1ba560dd32e8c12690538ecb09e14d1d07 | sha256:2baae1ac3348e75bb3b6a716214f47ecf9e04267a3e83fe098e687ff9370595f |
| crates/mu-core/src/journal.rs | f6d1925d60b09752b4ebdd40c1f14891cea4882c | sha256:3d4f79ceaf66e0ee381530307a52529c2332f2ffbb78d77756dbee88c9bba9ce |
| crates/mu-core/src/journal/contract.rs | 9349b90e23415bba379704210ae1dba7224d5194 | sha256:77004cbd660f5608b73298ad7fc622680abebaa605c49983f62d04ccddb834b8 |
| crates/mu-core/src/journal/file.rs | 1289ca36f4a8ce2bda1a749208dfe836448a52cf | sha256:3ac34132ff03c21ba8685df535a514c208e926d6ab2128644cc8b1002dd7503f |
| crates/mu-core/src/journal/migrate.rs | 54bfe8ec48815d224ae2989ad16f6be89e445d43 | sha256:7aae50477b7af08279759513ba4640d7d1e46e8ca4ff2a035573e96eb4900c9a |
| crates/mu-core/src/lib.rs | 1f6d7a224f2ee9a4e14d63a2a673a3441e825cb1 | sha256:344baf78ebf02ecf3130d9c83b2b1593134616034b19562010a05d4b2cf2de86 |
| crates/mu-core/src/lua.rs | f746b292af2163511487edc664dfc264e2d4bc34 | sha256:a7e77d33a4060e66e7010c06d41fa958ed04de02a8807c57d0d8e138661d18f4 |
| crates/mu-core/src/player_names.rs | acb5610c52f5f646465515746fd460c62f3341dc | sha256:44889032ad459c506f370e2ce3551ad1f245319f953f1ad7fca1b89d90bae3ef |
| crates/mu-core/src/portal.rs | 9906581dd1037b41c0e4c8b64b0fc0d96f3fd928 | sha256:561cb9d7e8c5c54cbc08a5fef359f0dd0e5c13f20fbbffa4a4d85d2234587637 |
| crates/mu-core/src/registry.rs | 8fd49766288c5f9c1c62d2eb6818efc30b11ab31 | sha256:32ba5e8b6111ffcd239c929e73d42e36bf3e85d73ecc70573ed0f10f0c763dcb |
| crates/mu-core/src/rules.rs | ca8fa92a01fb8bd81891c5f9343991a7cfe64404 | sha256:6f1927aabece03efd6e0ba6898ab22d995d35d67ab02cd2336e6bcd2973abf27 |
| crates/mu-core/src/script.rs | 8b7e2569e19a1fccd78076d61f2c4021098dc1fe | sha256:ddeceb9a09334f716bfdcee8a43f7b280d591fa03acfaa8fa39ecab402b8d6df |
| crates/mu-core/src/session.rs | b42d727a71477260553c8c95601c0ba684fb2551 | sha256:45c8401b4a64f7eb7eb7513d47c305a367b230eacd8de341bbd9dac63015e12e |
| crates/mu-core/src/tls.rs | 5c35c393d972a96ff4206ffd37ca58339b2a3a50 | sha256:d83eebe38e88dd113653e2058939106099b9667f49c0746049444ea5292e646d |
| crates/mu-core/src/transport.rs | 0e218d1c155b5a28c4920227cabe8fa9d9f957f6 | sha256:4013dcf18de7728e0e76025c4736ecbfaadc395b0f54f8398bedd3585140a891 |
| crates/mu-core/src/world/builtin.rs | d7d41a6aaa2fb7f6dc731bac27947ef81e64d753 | sha256:c47f5f9edfee4633b131b590a8fc58b5e8337d5add59639889584e2fa6241241 |
| crates/mu-core/src/world/check.rs | c5f077efd68a83af34622847f5fcc2558d58f4ac | sha256:65d5121c8ad687762ba31a99d7585497dff2995082694f5c3da3cd6cefa13b4a |
| crates/mu-core/src/world/dir.rs | 827d6f44e2235939d4cd5aa81469c36ab85765d3 | sha256:84a1bceddff83818b4cf13514b8172336e4eac0c7725b2a2f7ff0c902dfe6558 |
| crates/mu-core/src/world/layer.rs | a38b98b3b542aa11f67b2d60a98ba352c0bf23c2 | sha256:574e195ae673aa3f4c869f19dd2eb070f3215883fcc0f591a8332b79af422bfb |
| crates/mu-core/src/world/mod.rs | 0179baf6f558e4bf1d1d544ef7ff754e41d7ec10 | sha256:a7e3598044057b1b62ef6b7d34b7b75944588167bace05dba6caa4fa911be7f7 |
| crates/mu-core/src/world/new_files.rs | b6c689bcd0dc6ce6908fc79feb7db8a75affb849 | sha256:f7d72ad563939a88cd5e1d60afa435dc6a69e2862386b88226aa72ff779f083a |
| crates/mu-core/src/world/resolve.rs | c2b219210c76f7fa3dc4d67a55d1d4d441f80271 | sha256:8af54fc4683a4bd75e0e0491158c51c17ae5d0c390da500a34d0263c9aae22e9 |
| crates/mu-core/src/world_name.rs | 92b2e474adb734be301749d8e0aa24d59161d18a | sha256:16b29cb6e4e2b153772d847fdb6b24dd78c39d4ed11d8d204b013845b4b1f3c7 |
| crates/mu-core/tests/connection.rs | ca0bd247701a773d665e25c91da876548402615a | sha256:42cd0f6c724a9f525ad772174c73c63b9cfaac3ecd7e1d821f02f9d637724456 |
| crates/mu-core/tests/empty_prompt.rs | efebb26062ff7bfdbd17b741aaa6608532e04d40 | sha256:907a9da0be9ec52f2af8cba36a54223f0e354ea3a8756fb35f7732795c9d3ddb |
| crates/mu-core/tests/hook_contract.rs | af045f416204567d16d90a2867680e446f75ee42 | sha256:2512abe5fd2e855f18b53271da033139836d209b3cc530ec3c9064b9daae6107 |
| crates/mu-core/tests/player_list.rs | 7387e2679c8d7907c32b2ca401a7ffca67286fa1 | sha256:b6bc0b0549145ebb9ee83732f570bb637d419c7e15e7cbd8478153830beadc88 |
| crates/mu-core/tests/portal.rs | 22a609a55424b60918918bdc6aed41ff10003711 | sha256:3470094ee949e939a093a69542c1c834dc643915e475057afdece5eae8bb9836 |
| crates/mu-core/tests/restore_hold.rs | c91df98426549c71792e8b674485a43c12cba745 | sha256:12b0b96a1fbfe34e67b78433accbb523d90785aace64a246fe5cf39c595d131b |
| crates/mu-core/tests/scripts.rs | 7cb88bc4e1921d7ea372d2c6d068bb84a1bb7f8c | sha256:3a5a5fa5f7ffab816cc953ac4ef7c625924b0aa17d56e401d31c2e8ccaa66834 |
| crates/mu-core/tests/support/mod.rs | 5fd3ae000e864b60faaaafe8dcbe65e168ada9e6 | sha256:1b6578e4e8c96493e0bb83dadac7d8b5e29b4f4faa93d3c9cc5d4aada1e4a6d2 |
| crates/mu-core/tests/tls.rs | 98d5a805e74eede5e2af961319bddcab17090647 | sha256:99fcaf3969c216c7882f02aa8251f7d9f0ac8c94d5cd39006d42032a1fbefe5e |
| crates/mu-core/tests/world_config.rs | bc7adb1aa0a55cade0327216a55493e477870bea | sha256:98fad1ba28a9777d456f53422bc6d4ad16c121f65a7a718e798a89414f8dbc17 |
| crates/mu-fake-server/src/contract.rs | 02a0ee3cdfd28fb2507f2b32c92323d493f0bdc6 | sha256:1c9d94681db10623012f261c577f23d5bdf7041b039bc26af6b744e0e93e3070 |
| crates/mu-fake-server/src/memory.rs | 3f00de8e095650a31a436b0f0855363b55934155 | sha256:7c562232ce4cb2487d7aa786b38fe4f58366c0ce058ce75b13e760429e841429 |
| crates/mu-fake-server/src/scripted.rs | d88fdad9f68f95f3336464f14d77ee31dafce559 | sha256:681d0bc21662bc3e0abc98162ac62c4611855494d4e4b40981734aee7097ed4d |
| crates/mu-model/src/calls.rs | 5e5b0b31a514eec27bbfae624f4e4bbbaedd23da | sha256:343c4744a27f562d7323f3fba999731e026a4a4c0d189b70571efe2117a792ce |
| crates/mu-model/src/commands.rs | 65f1a0e9c939ffe46b5268e153d3bde1b580b55b | sha256:cadf9d7177e0e47e0852126c9a7e265bd0816876a248f19d7b2e59e71dc15d98 |
| crates/mu-model/src/core.rs | 29678b14596b635c313c57e8678ebe392fef6858 | sha256:c2f9de1c22c5cf26407c768598090e105259ce11807c507166564f4be78d5763 |
| crates/mu-model/src/edge.rs | 44a198a0e0b8578c7440256f99b17a3aaf2e33aa | sha256:c817b5c633e1b1cc07f3756e54d9cd12a42e24a1abb8cd0333bfc103de700306 |
| crates/mu-model/src/input.rs | a02dc0da4c4f41818eade697c6fb36c46d0413e4 | sha256:f135d2bdd2d7ebf08a0a8efd7bdcede635e9381865972fd958243cbf31cf1960 |
| crates/mu-model/src/key.rs | 8135d7a53700e2bab3defa060c60a8b108c8173e | sha256:13eb66c70f9552c53b957c5f5e58ed4b8daadfbfdeb48df1a8b9192b0b831c18 |
| crates/mu-model/src/layouts.rs | 78f3e3255175db0be3387d6ab019d10aa64f6a2c | sha256:694b24dfb472c91f77a1d48a3c647f67924f674bb7de06c0acb679f1eb721c30 |
| crates/mu-model/src/plan.rs | 0bd1a29b7e2b65df29f1f82e5aa17e60aa635e8c | sha256:f89986957225356c367eb94b3bfd82909e20b06bd38a0ed8501c30af71e62f4b |
| crates/mu-model/src/quote.rs | beb464faf8b1055c9a237a765699bff187f46872 | sha256:87a1c5902c74967276837b8f014894c65009dff93c7edaa0dda0e33ae819d7db |
| crates/mu-model/src/server.rs | f7d30b479717c57ef89930d7aab265e3a802c623 | sha256:8b0cfc21318416d015e6cc01fa0eef2a6041997ef3a2b51d969b685e24ad51df |
| crates/mu-model/src/state.rs | 9c7aba2f4129bfadeb653cfdb1d68a011b8771f2 | sha256:f3179296fa5d1e9f1aafc2c938c00e8034d32d65384cd37390d1abe9e0b8ef5b |
| crates/mu-model/src/state/dividers.rs | 90706506742cefbe37cc886e5b0b947e2f7a544e | sha256:92451f9cfc7bf2d2671e3c9ba46a85b101a9b4f53374cfcb39d5c6661a187e75 |
| crates/mu-model/src/state/fill.rs | f9505ddee2b7e47a2cc08e223cf256258a67f7ae | sha256:83cea7cf45ec01b6875f85cc414b151c00c955afb31bd3a326a90016bfdf2e1c |
| crates/mu-model/src/state/layout_set.rs | 4fb8abbc607859a74500d55763ae825573e0e6de | sha256:884e67a0187c29951af4867b8f83baee3643f1eac34cb3d9a2acdc523ab679d3 |
| crates/mu-model/src/state/lines.rs | 3ad93a6864618a2f37df3a7d3e3a7aaf8d55be61 | sha256:e617ff89acfd6c1738c83ef96dd80a1dbe2c22e614c1e62caf61dfeddc788a94 |
| crates/mu-model/src/state/notices.rs | d8366bcbb7a827cb1acc8bfc73321a59a13c342d | sha256:294687713032ffe3d9aa3ef0f60d6d417a1e573b60c851c14a6e438666cec87f |
| crates/mu-model/src/state/paced.rs | 7e871f4a81cb3d92d02ebb8abab1aa826b0a7cc2 | sha256:51999a13eb6e9ed8ce8b6c7db049dd1d0fa7e728704f547d8815dbee3212cd77 |
| crates/mu-model/src/state/renames.rs | fc4007c0f61512d8a20acad8310430c7fb42ebc3 | sha256:7e6a7f25b6b6b84d4b6cb5802d4b3f5a66b4a929c2c8427fcaf9e0d6c0d40421 |
| crates/mu-model/src/state/search.rs | db0dd4b78b7ca881f496152baf5e429301ae262f | sha256:af3e3f5fd90adaa1aa44c0b72cdff1e47252eb52dcca82b4c489ff61d3d7e693 |
| crates/mu-model/src/state/session.rs | e254485b0fd0be2f6df2cf1cf6bc9e415b714d5a | sha256:14dd97f5319d864e7cf75a4dd59e095537bb3c4927f5394b544bd400133c4251 |
| crates/mu-model/src/state/sight.rs | bc33d02a267079aedd680f5810a8f46c089bb0db | sha256:eb510b48d5f8564c6790be80136c120bfacf9bbcbefdc625e6f1fa22c5aa41e6 |
| crates/mu-model/src/state/tabs.rs | bfd48c8b831ebfd6efded88f652e88fe799e3e56 | sha256:34ce3f4b923b84d2f8a46e153a4379610eb5a32d48c187824c68763eff1f368d |
| crates/mu-model/src/state/tests.rs | e3f00d4c8f5b34c70fe28ea0b4d5d4d642665914 | sha256:fb0e30e12f04f8820361ed0574e2bdc9c38d01af130618ace2a95904d61a714f |
| crates/mu-model/src/tab_commands.rs | bf95a3aa16fa344476d47cf8b9a753a6b2136c2c | sha256:14a5261047ac340fc6373c989e28baf3b1f160351a5a6985c5629667176c1d26 |
| crates/mu-model/src/texts.rs | 99c77e55d6aea68b8b27c4f16181b69431afef16 | sha256:ea81829f10ca78cf40e6244a1d7c9e3764684d2a0465ec24c332bcd1b0237a63 |
| crates/mu-model/tests/changes.rs | 67a5ed7d1d767178887e588e1641615b8073123b | sha256:1a6c2f24246ec547a9d4cfc7585650bfdc601449efe2296911b3062bce52a3f7 |
| crates/mu-model/tests/commands.rs | 6a55ba7a9e60b9a002bd63cc0326b4bdb92dde5e | sha256:75c5842bb1147e9df8c27ba030c917e969a6cca2e043b708d15f1dee4f71da72 |
| crates/mu-model/tests/drive.rs | eaf0298c58fb64048747b032fb3561308b3437bb | sha256:49c23af07daaa7b9c224803273aae0de8524bb775f468abc8879c3a37cdc6ae0 |
| crates/mu-model/tests/fill.rs | f4dbeec665823f3790b27e904750d661472eb529 | sha256:1644bf0c4484026dea85c6d0c8d477ad4ac0be41e6e31b33af66442e23f0f3b4 |
| crates/mu-model/tests/layout_edit.rs | cebf12ffe462974ecf65fbcb794f6c7bd7e10d8d | sha256:6f317309944a26a6d0e587c855a288307af5dbdb8e2e88940ab24dbe764a2175 |
| crates/mu-model/tests/layout_writes.rs | 20ffc6ccfc5b9d3b116447079ea0cc7043cfe0b8 | sha256:297021a3d83b11b1f87c2b09e0759420745caedfeaa08da489912485a89de6ca |
| crates/mu-model/tests/pictures.rs | e1b8a5e65c3b06c0b774b960742eb38dc98426e1 | sha256:1036c79bab8dfe5d2e497e504439e7956b685478e6d6b132b61591e36e511016 |
| crates/mu-model/tests/presence.rs | eec447295559eb21123580863953f924655c4d2c | sha256:7a7af48b963946997ed11b9962e735e324b86c9c6ac4dfeea4cc06fb9bc036e2 |
| crates/mu-model/tests/quote.rs | e8a77d987e5d0f94ccf784b2819a57a872cb378d | sha256:89eb7fa38f8616e5afc62b9ac3e6f69f39436c96399e958212498790a10fae53 |
| crates/mu-model/tests/rename.rs | c7535d61a44a1d5e1ef1d4bbddba0e60e207d763 | sha256:2363e87ddd01e65af7d453017d47221ed0c4d59ef3edeed41c9988af3ecd0c58 |
| crates/mu-model/tests/seen.rs | d9b9746948a0a2b6ef56674880ece56220dc3539 | sha256:d5eea2b57ff2bd6ea534cad854390f31d2f81f21d8baa455c908f5310bfab112 |
| crates/mu-model/tests/snapshot.rs | f28381cc4cb43b38d8ed2db40b1920e6c753773a | sha256:ebd16348e450504a5b4099c8665a9064568c61cc3fc46e4853ebf61933b59082 |
| crates/mu-model/tests/support/mod.rs | a9afabca50eb800028e0f346a29b9ce543f6bf34 | sha256:f104c03db58568dcb35bfdbdaaec170dae2a4a836a62494aa5f6a2358346f677 |
| crates/mu-model/tests/unseen.rs | cfe166975affed5b49bddaf0aab2dfea0d96b586 | sha256:9aa32ec54f5bb0738f1ff03f2193e73721bf9d16811a4d074f2b6c77dbd73f6c |
| crates/mu-proto/proto/mu/v1/portal.proto | 5e9de6e4c53dde0c5ec7d6b6f1a458347904b1d6 | sha256:d4facb9abdb076fc7ce713dcd5ce41899425c387c992cd10f5836c60e3982e0d |
| crates/mu-proto/src/lib.rs | 66f3ee59cc1cfdb2fb9a39a93c9e37e998e7f5ef | sha256:6abb28b8c6011f247bb868a30a8b8f10a7b86ceda18167aada14014bb583b814 |
| crates/mu-server/src/backup.rs | ac96b1cc0f188db045009e404edbd1a73029ef32 | sha256:2c28a39fbacb572fd3b209e8160aed7c5ff5e15ba9d9cd96e445cd43b5c5c5b3 |
| crates/mu-server/src/control.rs | 913c4832e0d2356d8328d27a66c0409c4e9160e8 | sha256:f5ccda8542da8daceb042fbeb474f2cf9ac909850179c7831f1d6f283d039413 |
| crates/mu-server/src/convert.rs | 5433a216f080fbf74a2bdc2d237dc1d55326a42f | sha256:4388afd4a99959b8dfa559f33906cadc96fc00b68538b86928260a206a9a5704 |
| crates/mu-server/src/host.rs | 100beb65df44c79b493070c2315a505d67b79a50 | sha256:d05f67aaa3d030c119d665a25b31c7cb5686b3d9657987cd37cf0c5fcee9392d |
| crates/mu-server/src/images.rs | 9616311c4fad39318cc330a5aa2138646e68d322 | sha256:dddfd234d9b140b082cbeb8b51eeb15e9f8debae673939b441a035866c46d087 |
| crates/mu-server/src/images/tests.rs | deb0e080fcb3e2b6dd356d10c9a3fc73b769c0e3 | sha256:6def5693f57a150474cdea81f5afb147326d26240cf8bafa56946df3a8989e0d |
| crates/mu-server/src/migrate/output_worlds.rs | 394046fde224fe387341e37e12c09ebbde3b7669 | sha256:e3498abf06b376cb37f71456e60cf2fbabd1e8322316188c42f28295c161273a |
| crates/mu-server/src/presence.rs | a2192afc534c33eb771c46926c05faa65833715f | sha256:8872da730687aa1587c4c7c0971cacf0c7e3c83fe18961d9b7aaba355cb788b5 |
| crates/mu-server/src/presence/api.rs | c11cd05957eb752541cc3d45d1b18329c4a85cc2 | sha256:bc72a1d963117eeac3fa4233abfaa59b1a2af970d0f3040dd2dd9a96cf71eaa9 |
| crates/mu-server/src/presence/store.rs | 256c0c416128894128ace6c02f5f62540929cca1 | sha256:4a3596e4d56f71c915d226eeffb3a3c6120816775678af1584d883367d2a2906 |
| crates/mu-server/src/presence/tests.rs | c2b1d46a3358f434928e1bf78d588d2cddc6bc70 | sha256:5c7a9d8b4db936208b70ecd4deee8736bd11ee64f2a800bd298896eb4ee3ac4a |
| crates/mu-server/src/secrets.rs | a1f749f3086bc438e299040bd20d5c4286a6fe26 | sha256:18be0d460a23672d514b69a8b5c4e8c3f0a27730298050221954a27c6c61cc4d |
| crates/mu-server/src/serve.rs | 3bf1f7d11c9bde911db227b5d4fc1a9967aa7a55 | sha256:abfc6450ed2a39ad68fb85dfada46711d20b5fb61e1836bd6d57228ca225b606 |
| crates/mu-server/src/service.rs | 6a9c103e1e2fec7fd3e4fb10ee05dfa9bfea0490 | sha256:95dbaa1fb876a9a69598977c68b9f2155968e4616ad8a5fad7f564a5712b2d4d |
| crates/mu-server/src/store.rs | 99ba807583a57e2b889fd0bfaa08c255e673495e | sha256:b2c36dcd5b35123bfe629aae2016113616712a9fd61ea82e0ac4cb491af82c26 |
| crates/mu-server/src/store/rename.rs | c89a0602b753b64936240a788c793b4edd02fb5c | sha256:ea39952cbe034ab36c861cdd30380c0d6e6843dde3ee5280f5f431ce22a90432 |
| crates/mu-server/src/store/worlds.rs | 40fa34da93f2d2c8c9acb8d34d48e34b48bad7ed | sha256:cf7d61bdc4cb083e926f1d4fe638399f90fad66c494e25f694fb93f0d2dbd3e7 |
| crates/mu-server/src/test_api.rs | d2f4524f04356bdae5408907decc5f64dbb23e3a | sha256:464b2b7110d7bd6ac2df49dc6cb3a5c7bf92f35dad5ed944ed550075908fd356 |
| crates/mu-server/tests/config_migration.rs | d8807535e9ec19374b90a74f67660157481062b9 | sha256:14ceae9d4bf24e08880852c8d61147fa02abcd480156e0dae46541d4c427eef7 |
| crates/mu-server/tests/host.rs | 1c6f2623980fc1f44a125b734566088ecb676d55 | sha256:e0d0e7a90fe98de9dcb22ebe61c7398628c32c6ab6b2dabf8367397f5f8e3a13 |
| crates/mu-server/tests/live_games.rs | f6948a99c28fbcac9ced9c93054e25d2de0d6704 | sha256:4dcc5a4e5c7e7f49a71d3c2edd6aa6010b02f9ce8419392318811d364aa60d81 |
| crates/mu-server/tests/store.rs | 5506d00c398ea79cf41f3aaf72ea576f30da85fb | sha256:1ab6f16646a2b2d60e0fd037345150229207ffd497c342f34fc2043d46d6e79f |
| crates/mu-tui/src/arrange.rs | c24b28852bab647d6efc0e8529c5b6a29204390c | sha256:223247eec8cb5b9d0c0b32fbf645a5b02fc271c6cfd04b0d03cf8f5895f5e643 |
| crates/mu-tui/src/arrange_view.rs | b8b2f9ea017279b120c80041dc3ed81ae3b20c02 | sha256:18307a466d7ca12c6176d85d00b9e097aa2166a75e131659cdb576a31cdb062b |
| crates/mu-tui/src/geometry.rs | a43693c5d30e6a582d426b677c18ee7bb9c2c1cd | sha256:e0a74faa7b6ac536fe44ba0a1a08ed7810b48e695a28f4fb8c2ebc6f9e29b9dd |
| crates/mu-tui/src/model.rs | 992352bb6a569cbc44867fc692449ca35de8d00f | sha256:114905a78014ad976a02a91ca059b1b7b002bc6bd3ee5e0102017d6e4562640c |
| crates/mu-tui/src/model/editors.rs | 8052061b8d7fc489c216005278462ebf327aabbf | sha256:9550c5f8f8f733d704afc3c933bec4eea98545abb7b85973bab1d09db659d17e |
| crates/mu-tui/src/registry.rs | 7d8f3dc1dc19789ed010be642ff5916ea91b140e | sha256:13e9723c7ad5900caf7ef24a26551adfad9adf50b8b44e9916d4a0fa01f03ace |
| crates/mu-tui/src/statusline.rs | 780fdb3ddb8006b76745fce5bd7d445f98c63aee | sha256:d9ee1b7ba53fb529c29ef1c5f9f0e4c24db5a2b274358630e8e97701e4191458 |
| crates/mu-tui/src/update.rs | 7fb35693b6574b8765aad68709fbceebc7211a91 | sha256:725a313099c07efd1ee486dc8a763cae6f85785628d336fe36a977ef7281bbeb |
| crates/mu-tui/src/view.rs | 27b13d86657224860557c804669c9dd5ae033012 | sha256:a22d95438be6cffe653ae31cd571d6a8fde91431407dd184d59831d6d5aacf65 |
| crates/mu-tui/tests/app.rs | f21e85aae9194cb296b220d03841a996c3f6c8b7 | sha256:5feb79d098bf2cd052e6f7b765c94667e7d7afa799eee3f8101c917f112566ef |
| crates/mu-tui/tests/arrange.rs | 539986990a19e6875bf2f12d8f3d2a518174a45e | sha256:034952b5c749e63af146f1c2fd0aaef8e29fa6b6bb250bd57f09007840d61645 |
| crates/mu-tui/tests/history_search.rs | 3d9892ec2aadac81f1745472148a528b5010fa8b | sha256:606bdf5cc948356af2c4e51d70996ecd44a5395a92868db18e3ed2a157b3d919 |
| crates/mu-tui/tests/search_view.rs | 2a649381e25a6c38617b92633212a6fdecaba6f8 | sha256:a939a06bf277dc66cfe88e0f7519b210711bfac2b21990d48445134d69d51378 |
| crates/mu-tui/tests/send.rs | b3f656afd38886eb90833f47663699ecc7c6f6df | sha256:0048c05e9006631ddda647365af2e9650b6f75a690cf6cdb9b343801f1c08b84 |
| crates/mu-tui/tests/status_column.rs | 762b8be1e430637289606dedaa8d5af745bdf033 | sha256:74e3eab1703d3fef8db6cc6851f7ab108fbe44aa050d409542c3d322a3c3a4c6 |
| crates/mu-tui/tests/support/mod.rs | ba9dd49b085f52e50cccb17134931da1ade8dcdb | sha256:29c83bb2b55180eb1d951bd9f463187dbde764bc345d5bfd788b5121b42b8f02 |
| crates/mu-tui/tests/update.rs | 9567bf831131dcf0c36dd9632f600b80548c37d8 | sha256:03845464241de172aaa9e8740c8b87536d4eb2651d07660cac097ddc25863fcc |
| docs/src/content/docs/decisions/concurrent-worlds.md | bdb8402d18d17b67a99396a1395cf483662addd8 | sha256:faf39088fd6a538dab02626e01816e75303e543a5435ed9d8f086973570b2df1 |
| docs/src/content/docs/decisions/ids-and-names.md | 749279abad5f250a83ebabac2c5c33d7ce75139d | sha256:93fc95b688a10f566ec4cbd6ab9a1c73e528b692dd73eed3fe538a803892b98b |
| docs/src/content/docs/guides/configuration.md | acda806d7b43609e7f2cdadbc3fcf5e9e793c408 | sha256:c9223f8c5230eb0bf1a65492cff2aba299214bbc81bf5bbb471b7bbceda3d540 |
| docs/src/content/docs/guides/layouts.md | f73227d39f8ec00ecb2286635a941302cf258373 | sha256:ee6ca6833dafb93edefbe22e36257cbd9043347584abbb58461e607472f30bf1 |
| openspec/changes/name-in-code/.openspec.yaml | 065b38996b4d5d726110a66662ebf6bf805b448d |  |
| openspec/changes/name-in-code/clarify.md | f7433afb09ca25ca0f66f6d39f612852afb374c9 |  |
| openspec/changes/name-in-code/design.md | 4c60841653acf6e64c102a96ba773aa6c2e9b1da |  |
| openspec/changes/name-in-code/explore.md | e96a79501defec3945d62a19cf8e60a86472b417 |  |
| openspec/changes/name-in-code/proposal.md | 8fd168d3c1c22ef8fe6c30afa8f7c0215cf93d9c |  |
| openspec/changes/name-in-code/specs/config-store/spec.md | 869d8c2d194ee8df7cac549f4b74cea3283d6f9f |  |
| openspec/changes/name-in-code/specs/ids-and-names/spec.md | ea80d01d715786d4ee6db0f767ac19ec2ecc1dd4 |  |
| openspec/changes/name-in-code/specs/lua-scripts/spec.md | bbe0f7d139ac72f15ccce64a69638421a3a5b00d |  |
| openspec/changes/name-in-code/specs/world-config/spec.md | 5406e34471af47ba7e52e1459ce37fe237770545 |  |
| openspec/changes/name-in-code/tasks.md | sha256:e42e8ade6bc785b63c69d982c6f2e4302bb4eb9bd1ab395f069091ee2edade02 |  |
| openspec/review.json | absent |  |
| spikes/native-log/src/bin/nlog.rs | b2f40d4679641c745b7865fdb47b64db3464b8be | sha256:c50a86d82a1c05bc0b071bc7826d9a6f9a82f03ff5f4d0058b3607532750a98e |

## Plan review (2026-12-27)

Verdict approve at head 348a7f6bd75019fbd7f9f98e389b62377d078b18.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
