---
verdict: approve
phase: implementation
reviewed_at: 2026-12-30T16:38:20+00:00
head: ff08d4493f54a9d94ea0121763419dfeef303e9a
round: 3
next_id: 9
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

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-7 | verify | blocker | the requirement 'CI runs the tasks' is PARTIAL: The code does all that the requirement states. By a read, Slow::connect sleeps 100 ms after a connect that succeeds, wraps both transports of host.rs, and touches no login and no script reload. The gap is a test: no test fails if DELAY becomes 0 or connect_step does not use Slow, so the last AND of 'CI runs the tests with a slow connect' is unproved. A test in mu-server with paused time could check it before the merge. D3 chooses review alone, and the operator accepted this same gap as R-7. | review > requirement — "CI runs the tasks" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-3 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/mu-portal/mu-portal/issues/1135 |
| R-4 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/mu-portal/mu-portal/issues/1135 |
| R-7 | blocker | accepted | Sean agreed on 2026-12-30 that review alone covers the last step of the slow-connect scenario |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e91b7b0a70a6949558b2a455ea554b6e39f2eb84 | 6bd6f22ee6c6dea3160a232f73bb06972ee1fe27a166182745fd8f57781e13ee | bde7ed4a23bb | approve-with-notes | 4 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 7b3fd3e8a74b73ea04200deee558df514c42f7f6 | 6f15de884b95d60c14817c593374fe4cee30f2b769039625b410097fd671e0a4 | 98e4288474cc | changes-requested | 4 | 0 | 0 | 2 |  |
| 3 | implementation | pass | ff08d4493f54a9d94ea0121763419dfeef303e9a | 5d31a2a341d8f99efbdc0b6b092d4583787aa8fc22be96acabdf638ac519a1c8 | 2a58ad93de88 | approve | 0 | 1 | 0 | 3 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI runs the tasks | PARTIAL | .github/workflows/ci.yml:151 — "run: mise run test:slow-connect"; mise.toml:240 — "run = "cargo nextest run --workspace --features mu-server/slow-connect --locked -E 'package(=mu-cli)'""; crates/mu-server/src/slow_connect.rs:15 — "const DELAY: Duration = Duration::from_millis(100);"; crates/mu-server/src/host.rs:98 — "let transport = connect_step(transport);"; crates/mu-cli/tests/repo_config.rs:942 — "assert_eq!(steps_that_are_not_tasks(&workflow, &mise), none, "{name}");"; crates/mu-cli/tests/repo_config.rs:951 — "assert_eq!(releases_in_workflow(&workflow, &releases), none, "{name}");"; crates/mu-cli/tests/repo_config.rs:1549 — ".position(\|step\| step["run"] == "mise run test:slow-connect")"; crates/mu-cli/tests/repo_config.rs:1554 — "assert_eq!(step["if"], "matrix.os == 'ubuntu-latest'");"; design.md > D3: The delay sentence is checked by review — "The owner agreed on 2026-12-30 to review alone for the last step of the scenario." | The code does all that the requirement states. By a read, Slow::connect sleeps 100 ms after a connect that succeeds, wraps both transports of host.rs, and touches no login and no script reload. The gap is a test: no test fails if DELAY becomes 0 or connect_step does not use Slow, so the last AND of 'CI runs the tests with a slow connect' is unproved. A test in mu-server with paused time could check it before the merge. D3 chooses review alone, and the operator accepted this same gap as R-7. | 3 |
| The filter shows the matches in one ranked list | MET | crates/mu-tui/src/entry_view.rs:526 — "let ranked = rank_entries(&self.filter, &ids);"; crates/mu-tui/src/entry_view.rs:528 — "vec![Row::NoMatch]"; crates/mu-tui/src/entry_view.rs:607 — "add_tier(&mut ranked, rank_words(filter, &texts));"; crates/mu-model/src/rank.rs:32 — "found.sort_by_key(\|(_, rank, _)\| *rank);"; crates/mu-config/src/matching.rs:35 — "let reads_case = text.chars().any(char::is_uppercase);"; crates/mu-tui/tests/update.rs:3461 — "first_entry(&model).starts_with("world-disconnect")"; crates/mu-tui/tests/update.rs:3478 — "upper == ["no match"] && first_entry(&model).starts_with("editor-undo "),"; crates/mu-tui/tests/app.rs:6766 — "assert!(row.starts_with("world-next "), "{row}");"; crates/mu-tui/tests/app.rs:6773 — "assert_eq!(first_palette_row(&app, &buffer).trim_end(), "no match");" |  | 3 |
| A call that the server cannot finish exits with status 1 | MET | crates/mu-server/src/store/worlds.rs:436 — "{name}: the files hold the world, but the server could not read the configuration directory again: {}"; crates/mu-server/src/store/worlds.rs:388 — "{name}: the file is gone, but the server could not read the configuration directory again: {}"; crates/mu-server/src/store/worlds.rs:452 — "{name}: the files hold the world, but it does not resolve: {reason}"; crates/mu-server/src/store.rs:1245 — "failure: Some(Notice::new(&name.to_string(), &error.to_string())),"; crates/mu-cli/src/world.rs:422 — "finished(crate::print("world", &lines), &reply.failures)"; crates/mu-cli/src/world.rs:476 — "ExitCode::from(1)"; crates/mu-cli/tests/world_edit.rs:963 — "&["could not read the configuration directory again"],"; crates/mu-cli/tests/world_edit.rs:965 — "assert_eq!(stdout(&output), "alpha/aria: removed\\n");"; crates/mu-cli/tests/world_edit.rs:1023 — "the files hold the world, but the server could not read the configuration directory again"; crates/mu-cli/tests/world_edit.rs:1026 — "assert_eq!(stdout(&output), "characters/alpha/bryn.toml\\n");"; crates/mu-cli/tests/world_edit.rs:1027 — "assert!(exists(dir.path(), "characters/alpha/bryn.toml"));" |  | 3 |
| A reload applies changed scripts to the open session | MET | crates/mu-core/src/world/mod.rs:885 — "texts(self).eq(texts(other)) && self.types == other.types && login(self) == login(other)"; crates/mu-server/src/store.rs:1127 — "let _ = portal.set_hooks(&world.name, Some(load.hooks.clone()), load.notes, true);"; crates/mu-core/src/session.rs:1203 — "self.settings.hooks = hooks;"; crates/mu-core/src/session.rs:1209 — ".record(EventKind::Echo, Origin::System, SCRIPTS_APPLIED, 0)"; crates/mu-cli/tests/world_reload.rs:832 — "assert_eq!(game.connects(), 1);"; crates/mu-cli/tests/world_reload.rs:852 — "assert_eq!(game_gets(&server.client(), &game, WORLD, "x").await, "x2");"; crates/mu-cli/tests/world_reload.rs:1135 — "&& event.text == "scripts changed, applied""; crates/mu-cli/tests/world_reload.rs:1156 — "assert_eq!(system_lines(&events, WORLD).len(), 1, "{events:?}");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Workflow steps | [{"file":"crates/mu-cli/tests/repo_config.rs","test":"ci_steps_are_tasks"}] | covered | pass | 3 |
| No tool release in the workflow | [{"file":"crates/mu-cli/tests/repo_config.rs","test":"ci_states_no_tool_release"}] | covered | pass | 3 |
| CI runs the tests with a slow connect | [{"file":"crates/mu-cli/tests/repo_config.rs","test":"ci_runs_the_tests_with_a_slow_connect"}] | partial | pass | 3 |
| A filter in the help | [{"file":"crates/mu-tui/tests/update.rs","test":"a_filter_in_the_help"}] | covered | pass | 3 |
| An uppercase letter makes the match read case | [{"file":"crates/mu-tui/tests/update.rs","test":"an_uppercase_letter_makes_the_match_read_case"}] | covered | pass | 3 |
| Two words of a name | [{"file":"crates/mu-tui/tests/app.rs","test":"two_words_of_a_name"}] | covered | pass | 3 |
| No loose match | [{"file":"crates/mu-tui/tests/app.rs","test":"no_loose_match_in_the_list_of_commands"}] | covered | pass | 3 |
| A remove that cannot read the directory again | [{"file":"crates/mu-cli/tests/world_edit.rs","test":"a_remove_that_cannot_read_the_directory_again"}] | covered | pass | 3 |
| An add that cannot read the directory again | [{"file":"crates/mu-cli/tests/world_edit.rs","test":"an_add_that_cannot_read_the_directory_again"}] | covered | pass | 3 |
| A changed script with no reconnect | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_changed_script_with_no_reconnect"}] | covered | pass | 3 |
| A new script and a removed script | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_new_script_and_a_removed_script"}] | covered | pass | 3 |
| A reload with no change of a script keeps the state | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_reload_with_no_change_of_a_script_keeps_the_state"}] | covered | pass | 3 |
| A changed script starts with a new state | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_changed_script_starts_with_a_new_state"}] | covered | pass | 3 |
| A world that is not connected | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_world_that_is_not_connected"}] | covered | pass | 3 |
| A changed script beside a changed field, after a reconnect | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_changed_script_beside_a_changed_field_after_a_reconnect"}] | covered | pass | 3 |
| A reload that swaps the scripts records a system line | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_reload_that_swaps_the_scripts_records_a_system_line"}] | covered | pass | 3 |
| A reload with no change of a script records no system line | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_reload_with_no_change_of_a_script_records_no_system_line"}] | covered | pass | 3 |
| A reload that adds a world records no system line | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_reload_that_adds_a_world_records_no_system_line"}] | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(/cannot_read_the_directory_again/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_uppercase_letter_makes_the_match_read_case) + test(=a_filter_in_the_help)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_words_of_a_name) + test(=no_loose_match_in_the_list_of_commands)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(/^ci_/)'` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_runs_the_tests_with_a_slow_connect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_states_no_tool_release)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_steps_are_tasks)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_remove_that_cannot_read_the_directory_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_that_cannot_read_the_directory_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_beside_a_changed_field_after_a_reconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_starts_with_a_new_state)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_with_no_reconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_script_and_a_removed_script)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_that_adds_a_world_records_no_system_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_that_swaps_the_scripts_records_a_system_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_keeps_the_state)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_records_no_system_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_world_that_is_not_connected)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_loose_match_in_the_list_of_commands)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_words_of_a_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_filter_in_the_help)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_uppercase_letter_makes_the_match_read_case)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_runs_the_tests_with_a_slow_connect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_states_no_tool_release)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_steps_are_tasks)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_remove_that_cannot_read_the_directory_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_that_cannot_read_the_directory_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_beside_a_changed_field_after_a_reconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_starts_with_a_new_state)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_with_no_reconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_script_and_a_removed_script)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_that_adds_a_world_records_no_system_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_that_swaps_the_scripts_records_a_system_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_keeps_the_state)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_records_no_system_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_world_that_is_not_connected)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_loose_match_in_the_list_of_commands)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_words_of_a_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_filter_in_the_help)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_uppercase_letter_makes_the_match_read_case)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The PARTIAL grade of 'CI runs the tasks' has the same cause as row R-7 of prior.json, which is accepted. Nothing new was found for it, and the code at head holds for the whole requirement.
- verify: The Impact section of proposal.md names only the renamed test in crates/mu-tui/tests/update.rs. The change also edits line 1135 of crates/mu-cli/tests/world_reload.rs, where the test now states the text of the system line as a literal.
- verify: tasks.md holds no read check and no open task, and the prompt names no unnamed files.
- verify: The test of 'No loose match' reads the first row of the list only. A loose match puts an entry in that row, so the test fails on it. The build of the list makes 'no match' the only row, and the uppercase test compares the whole list with it.
- verify: The tests of this requirement run the client model in one thread with no wait, so no wait needs a check.
- verify: No scenario of the requirement shows a world that the server could not apply after a good second read. The code gives a notice for it in apply_added and in WorldEdit::apply, and finished gives status 1. The closed row R-4 holds this gap, and there is no new evidence.
- verify: The fixes of R-5, R-6 and R-8 hold: the requirement names the scripts, the type chain and the login name, as same_scripts compares them, and system_lines compares with the literal text.
- verify: No scenario states a changed login name or type chain. The test each_field_that_can_wait changes the login name and asserts the line of a swap in the output of the reload.
- verify: unlisted-edge: a server with --wait-for-restore records no system line for a swap, because it records nothing before the restore. The test a_held_session_records_nothing states this.
- verify: unlisted-edge: a connected world whose character file left at one reload and is back at the next counts as added, so it gets new hooks and no system line, with a changed script or without one.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: CI runs the tests with a slow connect"],"with that feature, each connect of the server to a game takes 100 ms longer"] | resolved | resolved in round 2 from fixed cf1e84f593e2a1bde60a2cbd61393c7941aac15c | 1 |  |  | The scenario states a delay of 100 ms. The test that task 1.5 names checks only the step, its condition and the words of the task. The review-only statement covers only that no other step is delayed, so neither a test nor a stated review covers the 100 ms. |
| R-2 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Scenario: CI runs the tests with a slow connect"],"each connect of the server to a game takes 100 ms longer"] | resolved | resolved in round 2 from fixed c263000a896cc97bf7a3e846814a405800abf31e | 1 |  | severity? should-fix 0.67 | The scenario says that each connect takes 100 ms longer. A connect that fails, such as a refused port, returns before the delay, so it takes no longer. |
| R-3 | 1 | 1 | suggestion | beyond-scope |  | ["artifact",["specs/entry-view/spec.md","Requirement: The filter shows the matches in one ranked list"],"The match SHALL ignore case, unless the filter holds an uppercase letter."] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/1135; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.60 | The requirement says that the match ignores case with no uppercase letter in the filter. No scenario of it types a lowercase filter against an entry text with an uppercase letter, and Not covered does not list this. The new title makes clear that the scenario shows only the other half of the rule. |
| R-4 | 1 | 1 | suggestion | beyond-scope |  | ["artifact",["specs/world-editing/spec.md","Requirement: A call that the server cannot finish exits with status 1"],"the server could not apply the world or could not read the configuration directory again"] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/1135; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The requirement has two causes for status 1. Both scenarios show the second read that fails. No scenario shows an add whose world the server cannot apply, and Not covered does not list it. |
| R-5 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload applies changed scripts to the open session"],"A reload that changes no script of a world SHALL keep the Lua state of that world."] | resolved | resolved in round 3 from fixed fa16c85681e83d93a35e3ac9d2299a581f587c15 | 2 |  | severity? should-fix 0.76 | The requirement says that a reload that changes no script of a world keeps its Lua state. The code also compares the type chain and the login name. A reload that changes only the login name of a world with a script gives the world a new Lua state, and its journal gets the line of a swap. So the text of the delta does not say what the merged code does. |
| R-6 | 2 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/world_reload.rs",1135] | resolved | resolved in round 3 from fixed 1591f5b81f4780f37bd7c4396f213adaf1744e91 | 2 |  |  | The scenario of the system line names the exact text `scripts changed, applied`. Its test compares the event with the constant that the session records, and no other test states the text. If the constant gets another text, each test still passes. |
| R-7 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"CI runs the tasks"] | accepted | ticket: none; reason: Sean agreed on 2026-12-30 that review alone covers the last step of the slow-connect scenario |  | operator override |  | the requirement 'CI runs the tasks' is PARTIAL: The code does all that the requirement states. The gap is a test: the scenario 'CI runs the tests with a slow connect' ends with 'each connect of the server to a game that succeeds takes 100 ms longer', and no test fails if DELAY becomes 0 or Slow is not used. A test can check this before the merge. D3 of design.md chooses review alone and records the owner's agreement. So either the operator confirms D3 and accepts this grade, or the last AND leaves the scenario, or a small test in mu-server checks Slow::connect with paused time under the feature. |
| R-8 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A reload applies changed scripts to the open session"] | resolved | resolved in round 3 from fixed fa16c85681e83d93a35e3ac9d2299a581f587c15 | 2 |  |  | the requirement 'A reload applies changed scripts to the open session' is PARTIAL: Two parts do not hold. First, the requirement says "A reload that changes no script of a world SHALL keep the Lua state of that world." An input that breaks it: `alpha/aria` has `scripts/global/a.lua`, and the user changes only `name` of the table `login` in `characters/alpha/aria.toml` and runs `mu config reload`. `same_scripts` then gives false, so the world gets a new Lua state and the journal gets `scripts changed, applied` (ver-1). The spec text is wrong here, not the code. Second, no test fails if the text of the system line is not `scripts changed, applied`, because the test reads the constant of the production code (ver-2). |

## Reviewed files

| path | content | patch |
|---|---|---|
| crates/mu-cli/tests/world_reload.rs | 47b9b427e392362d49c3176c23338460a7b86426 | sha256:f3c3b71ebf9f902b95d51b12b3f55f24a6b75f4c9b59647f6fccccb922a099e4 |
| crates/mu-tui/tests/update.rs | cdfd321727fe1e06135ceac4369b353ead35b482 | sha256:4d44b1b1fff88fa40b484b5186b22cf9021089da1d4a0eb42fa06863f49dc775 |
| openspec/changes/spec-followup-scenarios/.openspec.yaml | cebb17cca70ea5214c9e06a74bc5adb3891a4bd8 |  |
| openspec/changes/spec-followup-scenarios/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/spec-followup-scenarios/design.md | 46f7a38c34ad1ca9537e4041e0fe7398ede4cf98 |  |
| openspec/changes/spec-followup-scenarios/explore.md | 79d1a835c8f8b5ad02ac23e50081269d7b34dd98 |  |
| openspec/changes/spec-followup-scenarios/proposal.md | b2edeee431f70c4bd7e958587f549b7a38a4d819 |  |
| openspec/changes/spec-followup-scenarios/specs/developer-workflow/spec.md | ba64d3fdfaf159308c9373a38a299f213ac0d43f |  |
| openspec/changes/spec-followup-scenarios/specs/entry-view/spec.md | f1b8d1f16ce946dc12717714f9f9d34e409e020c |  |
| openspec/changes/spec-followup-scenarios/specs/world-editing/spec.md | df24ca5689b4a4e8b59907b8d179d4e17841470d |  |
| openspec/changes/spec-followup-scenarios/specs/world-sessions/spec.md | a96f874ab7a6ea81e3c5af2bd1eff161282a537c |  |
| openspec/changes/spec-followup-scenarios/tasks.md | sha256:a73af665ddcae04e6130e905414a46fee75d5214157b6c530b64ffb9ac7f1e05 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-30)

Verdict approve-with-notes at head e91b7b0a70a6949558b2a455ea554b6e39f2eb84.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | in-change | The scenario states a delay of 100 ms. The test that task 1.5 names checks only the step, its condition and the words of the task. The review-only statement covers only that no other step is delayed, so neither a test nor a stated review covers the 100 ms. | specs/developer-workflow/spec.md > Scenario: CI runs the tests with a slow connect — "with that feature, each connect of the server to a game takes 100 ms longer" | In D3, in Not covered and in task 1.5, say that review alone also covers the length of the delay, 100 ms, by a read of `DELAY` in crates/mu-server/src/slow_connect.rs. Update the same sentence in proposal.md. |  |  | unmet-requirement |
| R-2 | plan-edges | suggestion | in-change | The scenario says that each connect takes 100 ms longer. A connect that fails, such as a refused port, returns before the delay, so it takes no longer. | specs/developer-workflow/spec.md > Scenario: CI runs the tests with a slow connect — "each connect of the server to a game takes 100 ms longer" | Write `each connect of the server to a game that succeeds takes 100 ms longer`, or list the failed connect under Not covered. A new spec text needs the yes of the owner. |  | severity? should-fix 0.67 |  |
| R-3 | plan-edges | suggestion | beyond-scope | The requirement says that the match ignores case with no uppercase letter in the filter. No scenario of it types a lowercase filter against an entry text with an uppercase letter, and Not covered does not list this. The new title makes clear that the scenario shows only the other half of the rule. | specs/entry-view/spec.md > Requirement: The filter shows the matches in one ranked list — "The match SHALL ignore case, unless the filter holds an uppercase letter."; scope basis: design.md > Goals / Non-Goals — "a change of a scenario that issue #1130 does not name" | List it under Not covered with the reason that the capability text-match has the scenario `No uppercase letter`, or plan a follow-up scenario that types `ic lines` in the palette. |  | severity? should-fix 0.60 |  |
| R-4 | plan-edges | suggestion | beyond-scope | The requirement has two causes for status 1. Both scenarios show the second read that fails. No scenario shows an add whose world the server cannot apply, and Not covered does not list it. | specs/world-editing/spec.md > Requirement: A call that the server cannot finish exits with status 1 — "the server could not apply the world or could not read the configuration directory again"; scope basis: design.md > Goals / Non-Goals — "a change of a scenario that issue #1130 does not name" | List the add whose files do not resolve after the write under Not covered, with the reason that issue #1130 does not name it. |  |  |  |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
