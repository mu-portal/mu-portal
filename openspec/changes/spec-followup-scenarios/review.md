---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-30T16:31:18+00:00
head: 7b3fd3e8a74b73ea04200deee558df514c42f7f6
round: 2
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
| R-5 | verify | blocker | in-change | The requirement says that a reload that changes no script of a world keeps its Lua state. The code also compares the type chain and the login name. A reload that changes only the login name of a world with a script gives the world a new Lua state, and its journal gets the line of a swap. So the text of the delta does not say what the merged code does. | specs/world-sessions/spec.md > Requirement: A reload applies changed scripts to the open session — "A reload that changes no script of a world SHALL keep the Lua state of that world." | Correct the requirement text in the delta, not the code. Say that the server loads the scripts into a new Lua state when a script, the type chain or the login name of a world with a script changed, and that a reload that changes none of them keeps the state. The text needs the yes of the owner. |  | severity? should-fix 0.76 | unmet-requirement |
| R-7 | verify | blocker | in-change | the requirement 'CI runs the tasks' is PARTIAL: The code does all that the requirement states. The gap is a test: the scenario 'CI runs the tests with a slow connect' ends with 'each connect of the server to a game that succeeds takes 100 ms longer', and no test fails if DELAY becomes 0 or Slow is not used. A test can check this before the merge. D3 of design.md chooses review alone and records the owner's agreement. So either the operator confirms D3 and accepts this grade, or the last AND leaves the scenario, or a small test in mu-server checks Slow::connect with paused time under the feature. | review > requirement — "CI runs the tasks" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-8 | verify | blocker | in-change | the requirement 'A reload applies changed scripts to the open session' is PARTIAL: Two parts do not hold. First, the requirement says "A reload that changes no script of a world SHALL keep the Lua state of that world." An input that breaks it: `alpha/aria` has `scripts/global/a.lua`, and the user changes only `name` of the table `login` in `characters/alpha/aria.toml` and runs `mu config reload`. `same_scripts` then gives false, so the world gets a new Lua state and the journal gets `scripts changed, applied` (ver-1). The spec text is wrong here, not the code. Second, no test fails if the text of the system line is not `scripts changed, applied`, because the test reads the constant of the production code (ver-2). | review > requirement — "A reload applies changed scripts to the open session" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-6 | verify | should-fix | in-change | The scenario of the system line names the exact text `scripts changed, applied`. Its test compares the event with the constant that the session records, and no other test states the text. If the constant gets another text, each test still passes. | crates/mu-cli/tests/world_reload.rs:1135 — "&& event.text == mu_core::SCRIPTS_APPLIED" | In `system_lines` of `crates/mu-cli/tests/world_reload.rs`, compare `event.text` with the literal "scripts changed, applied". |  |  | false-test |

## Repeats

None.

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

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI runs the tasks | PARTIAL | .github/workflows/ci.yml:151 — "run: mise run test:slow-connect"; mise.toml:240 — "cargo nextest run --workspace --features mu-server/slow-connect --locked -E 'package(=mu-cli)'"; crates/mu-server/src/slow_connect.rs:15 — "const DELAY: Duration = Duration::from_millis(100);"; crates/mu-server/src/host.rs:123 — "Arc::new(crate::slow_connect::Slow(transport));"; crates/mu-cli/tests/repo_config.rs:942 — "assert_eq!(steps_that_are_not_tasks(&workflow, &mise), none, "{name}");"; crates/mu-cli/tests/repo_config.rs:951 — "assert_eq!(releases_in_workflow(&workflow, &releases), none, "{name}");"; crates/mu-cli/tests/repo_config.rs:1554 — "assert_eq!(step["if"], "matrix.os == 'ubuntu-latest'");"; design.md > Not covered — "No test proves that the feature `slow-connect` delays a connect by 100 ms" | The code does all that the requirement states. The gap is a test: the scenario 'CI runs the tests with a slow connect' ends with 'each connect of the server to a game that succeeds takes 100 ms longer', and no test fails if DELAY becomes 0 or Slow is not used. A test can check this before the merge. D3 of design.md chooses review alone and records the owner's agreement. So either the operator confirms D3 and accepts this grade, or the last AND leaves the scenario, or a small test in mu-server checks Slow::connect with paused time under the feature. | 2 |
| The filter shows the matches in one ranked list | MET | crates/mu-tui/src/entry_view.rs:526 — "let ranked = rank_entries(&self.filter, &ids);"; crates/mu-tui/src/entry_view.rs:528 — "vec![Row::NoMatch]"; crates/mu-tui/src/entry_view.rs:607 — "add_tier(&mut ranked, rank_words(filter, &texts));"; crates/mu-model/src/rank.rs:32 — "found.sort_by_key(\|(_, rank, _)\| *rank);"; crates/mu-config/src/matching.rs:35 — "let reads_case = text.chars().any(char::is_uppercase);"; crates/mu-tui/tests/update.rs:3461 — "first_entry(&model).starts_with("world-disconnect")"; crates/mu-tui/tests/update.rs:3478 — "upper == ["no match"] && first_entry(&model).starts_with("editor-undo "),"; crates/mu-tui/tests/app.rs:6766 — "assert!(row.starts_with("world-next "), "{row}");"; crates/mu-tui/tests/app.rs:6773 — "assert_eq!(first_palette_row(&app, &buffer).trim_end(), "no match");" |  | 2 |
| A call that the server cannot finish exits with status 1 | MET | crates/mu-server/src/store/worlds.rs:436 — "{name}: the files hold the world, but the server could not read the configuration directory again: {}"; crates/mu-server/src/store/worlds.rs:388 — "{name}: the file is gone, but the server could not read the configuration directory again: {}"; crates/mu-server/src/store/worlds.rs:341 — "{name}: the file is gone, but the engine could not remove the world: {}; run the remove again or mu config reload"; crates/mu-server/src/store.rs:1245 — "failure: Some(Notice::new(&name.to_string(), &error.to_string())),"; crates/mu-cli/src/world.rs:414 — "warn_notices(&reply.failures);"; crates/mu-cli/src/world.rs:476 — "ExitCode::from(1)"; crates/mu-cli/tests/world_edit.rs:963 — "&["could not read the configuration directory again"],"; crates/mu-cli/tests/world_edit.rs:965 — "assert_eq!(stdout(&output), "alpha/aria: removed\\n");"; crates/mu-cli/tests/world_edit.rs:1026 — "assert_eq!(stdout(&output), "characters/alpha/bryn.toml\\n");"; crates/mu-cli/tests/world_edit.rs:1027 — "assert!(exists(dir.path(), "characters/alpha/bryn.toml"));" |  | 2 |
| A reload applies changed scripts to the open session | PARTIAL | crates/mu-server/src/store.rs:1127 — "let _ = portal.set_hooks(&world.name, Some(load.hooks.clone()), load.notes, true);"; crates/mu-core/src/session.rs:1203 — "self.settings.hooks = hooks;"; crates/mu-core/src/world/mod.rs:885 — "texts(self).eq(texts(other)) && self.types == other.types && login(self) == login(other)"; crates/mu-cli/tests/world_reload.rs:1156 — "assert_eq!(system_lines(&events, WORLD).len(), 1, "{events:?}");"; crates/mu-cli/tests/world_reload.rs:852 — "assert_eq!(game_gets(&server.client(), &game, WORLD, "x").await, "x2");" | Two parts do not hold. First, the requirement says "A reload that changes no script of a world SHALL keep the Lua state of that world." An input that breaks it: `alpha/aria` has `scripts/global/a.lua`, and the user changes only `name` of the table `login` in `characters/alpha/aria.toml` and runs `mu config reload`. `same_scripts` then gives false, so the world gets a new Lua state and the journal gets `scripts changed, applied` (ver-1). The spec text is wrong here, not the code. Second, no test fails if the text of the system line is not `scripts changed, applied`, because the test reads the constant of the production code (ver-2). | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Workflow steps | [{"file":"crates/mu-cli/tests/repo_config.rs","test":"ci_steps_are_tasks"}] | covered | pass | 2 |
| No tool release in the workflow | [{"file":"crates/mu-cli/tests/repo_config.rs","test":"ci_states_no_tool_release"}] | covered | pass | 2 |
| CI runs the tests with a slow connect | [{"file":"crates/mu-cli/tests/repo_config.rs","test":"ci_runs_the_tests_with_a_slow_connect"}] | partial | pass | 2 |
| A filter in the help | [{"file":"crates/mu-tui/tests/update.rs","test":"a_filter_in_the_help"}] | covered | pass | 2 |
| An uppercase letter makes the match read case | [{"file":"crates/mu-tui/tests/update.rs","test":"an_uppercase_letter_makes_the_match_read_case"}] | covered | pass | 2 |
| Two words of a name | [{"file":"crates/mu-tui/tests/app.rs","test":"two_words_of_a_name"}] | covered | pass | 2 |
| No loose match | [{"file":"crates/mu-tui/tests/app.rs","test":"no_loose_match_in_the_list_of_commands"}] | covered | pass | 2 |
| A remove that cannot read the directory again | [{"file":"crates/mu-cli/tests/world_edit.rs","test":"a_remove_that_cannot_read_the_directory_again"}] | covered | pass | 2 |
| An add that cannot read the directory again | [{"file":"crates/mu-cli/tests/world_edit.rs","test":"an_add_that_cannot_read_the_directory_again"}] | covered | pass | 2 |
| A changed script with no reconnect | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_changed_script_with_no_reconnect"}] | covered | pass | 2 |
| A new script and a removed script | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_new_script_and_a_removed_script"}] | covered | pass | 2 |
| A reload with no change of a script keeps the state | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_reload_with_no_change_of_a_script_keeps_the_state"}] | covered | pass | 2 |
| A changed script starts with a new state | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_changed_script_starts_with_a_new_state"}] | covered | pass | 2 |
| A world that is not connected | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_world_that_is_not_connected"}] | covered | pass | 2 |
| A changed script beside a changed field, after a reconnect | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_changed_script_beside_a_changed_field_after_a_reconnect"}] | covered | pass | 2 |
| A reload that swaps the scripts records a system line | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_reload_that_swaps_the_scripts_records_a_system_line"}] | partial | pass | 2 |
| A reload with no change of a script records no system line | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_reload_with_no_change_of_a_script_records_no_system_line"}] | covered | pass | 2 |
| A reload that adds a world records no system line | [{"file":"crates/mu-cli/tests/world_reload.rs","test":"a_reload_that_adds_a_world_records_no_system_line"}] | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(/cannot_read_the_directory_again/)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_uppercase_letter_makes_the_match_read_case) + test(=a_filter_in_the_help)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_words_of_a_name) + test(=no_loose_match_in_the_list_of_commands)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(/^ci_/)'` (round 2)
- exit 0: `mise run check` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_runs_the_tests_with_a_slow_connect)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_states_no_tool_release)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_steps_are_tasks)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_remove_that_cannot_read_the_directory_again)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_that_cannot_read_the_directory_again)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_beside_a_changed_field_after_a_reconnect)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_starts_with_a_new_state)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_with_no_reconnect)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_script_and_a_removed_script)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_that_adds_a_world_records_no_system_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_that_swaps_the_scripts_records_a_system_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_keeps_the_state)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_records_no_system_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_world_that_is_not_connected)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_loose_match_in_the_list_of_commands)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_words_of_a_name)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_filter_in_the_help)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_uppercase_letter_makes_the_match_read_case)'` (round 2)

## Dropped

None.

## Lens notes

- verify: The code of 'CI runs the tasks' holds in full. The grade is PARTIAL only for the untested last AND of the slow-connect scenario. D3 and 'Not covered' of design.md leave that part to review alone and record the owner's agreement of 2026-12-30, which this review cannot confirm from another source.
- verify: The review that D3 asks for: DELAY is 100 ms, Slow::connect sleeps only after the inner connect succeeded, and connect_step in host.rs is its only user. The login (session.rs write_login) and a script reload do not go through Transport::connect.
- verify: R-1 and R-2 are gone at head: task 1.5 and D3 state that review covers the 100 ms, and the scenario says 'each connect of the server to a game that succeeds'.
- verify: tasks.md holds no read check, and apply.json lists no open task.
- verify: The test no_loose_match_in_the_list_of_commands reads only the first row of the list. The code gives the row `no match` only as the single row of an empty result, and an_uppercase_letter_makes_the_match_read_case asserts the whole list in the same layout.
- verify: D2 and D4 hold for this requirement: the statement is the same as in the spec of today, and the one changed line of code is the name of the test. No code or page outside the change and the archive uses the old names.
- verify: The four tests of this requirement call the client in the same thread and rely on no wait.
- verify: The branch of the requirement where the server could not apply the world has no scenario and no test in these two. The code holds it: the notice of the engine goes to the failures of the reply, and each failure gives exit status 1. The closed row R-4 holds this point, so it is no finding.
- verify: The GIVEN `--script-watch off` holds in the tests of world_reload.rs through `MU_SCRIPT_WATCH=off` in `test_env` of crates/mu-cli/tests/support/mod.rs, so the watcher cannot supply the swap or a second line.
- verify: The test `each_field_that_can_wait` changes the login, the host, the port and TLS and no script, and it expects the line of a swap. The code of ver-1 is therefore intended, and the spec text is the part to change.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: CI runs the tests with a slow connect"],"with that feature, each connect of the server to a game takes 100 ms longer"] | resolved | resolved in round 2 from fixed cf1e84f593e2a1bde60a2cbd61393c7941aac15c | 1 |  |  | The scenario states a delay of 100 ms. The test that task 1.5 names checks only the step, its condition and the words of the task. The review-only statement covers only that no other step is delayed, so neither a test nor a stated review covers the 100 ms. |
| R-2 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Scenario: CI runs the tests with a slow connect"],"each connect of the server to a game takes 100 ms longer"] | resolved | resolved in round 2 from fixed c263000a896cc97bf7a3e846814a405800abf31e | 1 |  | severity? should-fix 0.67 | The scenario says that each connect takes 100 ms longer. A connect that fails, such as a refused port, returns before the delay, so it takes no longer. |
| R-3 | 1 | 1 | suggestion | beyond-scope |  | ["artifact",["specs/entry-view/spec.md","Requirement: The filter shows the matches in one ranked list"],"The match SHALL ignore case, unless the filter holds an uppercase letter."] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/1135; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.60 | The requirement says that the match ignores case with no uppercase letter in the filter. No scenario of it types a lowercase filter against an entry text with an uppercase letter, and Not covered does not list this. The new title makes clear that the scenario shows only the other half of the rule. |
| R-4 | 1 | 1 | suggestion | beyond-scope |  | ["artifact",["specs/world-editing/spec.md","Requirement: A call that the server cannot finish exits with status 1"],"the server could not apply the world or could not read the configuration directory again"] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/1135; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The requirement has two causes for status 1. Both scenarios show the second read that fails. No scenario shows an add whose world the server cannot apply, and Not covered does not list it. |
| R-5 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload applies changed scripts to the open session"],"A reload that changes no script of a world SHALL keep the Lua state of that world."] | fixed | fa16c85681e83d93a35e3ac9d2299a581f587c15 | 2 |  | severity? should-fix 0.76 | The requirement says that a reload that changes no script of a world keeps its Lua state. The code also compares the type chain and the login name. A reload that changes only the login name of a world with a script gives the world a new Lua state, and its journal gets the line of a swap. So the text of the delta does not say what the merged code does. |
| R-6 | 2 | 2 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/world_reload.rs",1135] | fixed | 1591f5b81f4780f37bd7c4396f213adaf1744e91 | 2 |  |  | The scenario of the system line names the exact text `scripts changed, applied`. Its test compares the event with the constant that the session records, and no other test states the text. If the constant gets another text, each test still passes. |
| R-7 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"CI runs the tasks"] | accepted | ticket: none; reason: Sean agreed on 2026-12-30 that review alone covers the last step of the slow-connect scenario |  | operator override |  | the requirement 'CI runs the tasks' is PARTIAL: The code does all that the requirement states. The gap is a test: the scenario 'CI runs the tests with a slow connect' ends with 'each connect of the server to a game that succeeds takes 100 ms longer', and no test fails if DELAY becomes 0 or Slow is not used. A test can check this before the merge. D3 of design.md chooses review alone and records the owner's agreement. So either the operator confirms D3 and accepts this grade, or the last AND leaves the scenario, or a small test in mu-server checks Slow::connect with paused time under the feature. |
| R-8 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A reload applies changed scripts to the open session"] | fixed | fa16c85681e83d93a35e3ac9d2299a581f587c15 | 2 |  |  | the requirement 'A reload applies changed scripts to the open session' is PARTIAL: Two parts do not hold. First, the requirement says "A reload that changes no script of a world SHALL keep the Lua state of that world." An input that breaks it: `alpha/aria` has `scripts/global/a.lua`, and the user changes only `name` of the table `login` in `characters/alpha/aria.toml` and runs `mu config reload`. `same_scripts` then gives false, so the world gets a new Lua state and the journal gets `scripts changed, applied` (ver-1). The spec text is wrong here, not the code. Second, no test fails if the text of the system line is not `scripts changed, applied`, because the test reads the constant of the production code (ver-2). |

## Reviewed files

| path | content | patch |
|---|---|---|
| crates/mu-tui/tests/update.rs | cdfd321727fe1e06135ceac4369b353ead35b482 | sha256:4d44b1b1fff88fa40b484b5186b22cf9021089da1d4a0eb42fa06863f49dc775 |
| openspec/changes/spec-followup-scenarios/.openspec.yaml | cebb17cca70ea5214c9e06a74bc5adb3891a4bd8 |  |
| openspec/changes/spec-followup-scenarios/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/spec-followup-scenarios/design.md | 46f7a38c34ad1ca9537e4041e0fe7398ede4cf98 |  |
| openspec/changes/spec-followup-scenarios/explore.md | 79d1a835c8f8b5ad02ac23e50081269d7b34dd98 |  |
| openspec/changes/spec-followup-scenarios/proposal.md | 36adedb8c9b3067ca2e51ffcbdfa677775393e68 |  |
| openspec/changes/spec-followup-scenarios/specs/developer-workflow/spec.md | ba64d3fdfaf159308c9373a38a299f213ac0d43f |  |
| openspec/changes/spec-followup-scenarios/specs/entry-view/spec.md | f1b8d1f16ce946dc12717714f9f9d34e409e020c |  |
| openspec/changes/spec-followup-scenarios/specs/world-editing/spec.md | df24ca5689b4a4e8b59907b8d179d4e17841470d |  |
| openspec/changes/spec-followup-scenarios/specs/world-sessions/spec.md | 137db2f1e288f59e949a62e94bfc714d14292af8 |  |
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
