---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-30T18:48:06+00:00
head: 44ffacdf023eeefb7e58e96413591dbdbe15172c
round: 3
next_id: 19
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
| R-13 | verify | blocker | in-change | the requirement 'Dependency policy' is PARTIAL: The code holds: deny.toml has every setting of the scenario, and the task check runs deny. The gap is the test. No test fails when a setting is loosened, for example with unused-allowed-source back to its default, because `mise run deny` then still passes. The approved table drops the old test (row 11) and tasks.md leaves the scenario to review, with no proof task. The operator must accept that, or a test must read these settings. | review > requirement — "Dependency policy" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-14 | verify | blocker | in-change | the requirement 'A pull request runs the Rust check on macOS only where the platform can matter' is PARTIAL: The code holds, and the tests of rust_systems.py prove the first six scenarios. The gap is the scenario "The job rust follows the decision about the systems". test_ci_skips_rust_by_the_decision_only checks the output macos of the job affected, but no test reads strategy.matrix.os of the job rust. If that expression gave Linux only for each answer, every test would still pass. Either the operator accepts review alone, or that test also compares the matrix expression. | review > requirement — "A pull request runs the Rust check on macOS only where the platform can matter" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-15 | verify | blocker | in-change | the requirement 'Git hooks call the tasks' is PARTIAL: The code holds: hk.pkl has each step, hook and glob of the three scenarios. The gap is the test. test_config.py reads only the hk pins and skippedPaths of hk.pkl, and `mise run hooks:check` still passes if a step such as config is removed. The approved table drops the old test (row 12), and there is no proof task. The operator must accept review alone, or a test must read the steps. | review > requirement — "Git hooks call the tasks" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-16 | verify | blocker | in-change | the requirement 'The main branch requires one check' is PARTIAL: The code holds, and test_ci_ok_covers_every_job proves the two scenarios about the aggregate check. The gap is "The ruleset names the aggregate check". test_the_script_asks_for_the_required_check ties the ruleset to the constant ci-ok, but no test reads the `name` of the job ci-ok, which is what GitHub reports. With `name: all-ok` in ci.yml, every test still passes. One assertion that compares that name with the ruleset closes it, or the operator accepts review alone (row 19 of the table). | review > requirement — "The main branch requires one check" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-17 | verify | blocker | in-change | the requirement 'CI runs the live tests for the changes that can break them' is PARTIAL: The code holds in full; only test proof is missing. No test at head fails if games.yml loses its schedule, its start by hand or a named path, runs on another system, or runs another task. No proof task covers these steps, so no row can be post-merge. The gap is a recorded choice and no oversight: the owner approved the drop of these tests (table.md rows 34, 35 and 37, D1), and task 2.1 names review alone. The grade follows the rule that a scenario with no failing test is PARTIAL at most. The operator must decide: accept review alone for these scenarios, or ask for tests of the runner, the run step, the schedule and the start by hand. | review > requirement — "CI runs the live tests for the changes that can break them" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-18 | verify | blocker | in-change | the requirement 'A change of a release file starts a dry run' is PARTIAL: The code holds in full. Only a test is missing: in the scenario "The files that start a dry run", no test fails when the tag filter `v*` changes, or when a path such as `mise.toml` leaves the list. The test proves only that the list is not empty and that each listed path exists. Tasks 2.2 and row 71 of table.md leave the rest to review on purpose, with the approval of the owner. The operator can accept that, or ask for a test of the tag and of the content of the list. | review > requirement — "A change of a release file starts a dry run" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-13 | blocker | accepted | The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  |
| R-14 | blocker | accepted | The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  |
| R-15 | blocker | accepted | The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  |
| R-16 | blocker | accepted | The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  |
| R-17 | blocker | accepted | The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  |
| R-18 | blocker | accepted | The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | c8d16a44d03608d251448b4f4fa6263fce171103 | 6730e47645f1c0e70cb6639a6fa8c16375ec2209e95638794dae70d8ef640ea3 | 4cc6cefa292f | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | b713c83363db3ed795740016d7ec73e9ceaff981 | e41155c59df4581a9b41502335f9aeca21b627bdba7194cd06246618ab4203d4 | c6c63ad03549 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 44ffacdf023eeefb7e58e96413591dbdbe15172c | 542049ddd5deb35b1b4cab2270a4e08bf5782cb1a156f43b5dc7b80b69c43214 | c6c63ad03549 | changes-requested | 6 | 0 | 0 | 12 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The client library links no network transport | MET | crates/mu-client/Cargo.toml:28 — "connectrpc = { workspace = true }"; Cargo.toml:53 — "connectrpc = { version = "0.10.0", default-features = false, features = ["; crates/mu-remote/src/transport.rs:125 — "impl ApiTransport for RemoteTransport {"; crates/mu-cli/tests/workspace_boundary.rs:771 — "assert_eq!(violations(support::repo_root()), vec![]);"; crates/mu-cli/tests/workspace_boundary.rs:1206 — ".filter(\|library\| links(&graph, "mu-client", library))"; crates/mu-cli/tests/workspace_boundary.rs:1208 — "assert_eq!(linked, Vec::<&str>::new());" |  | 3 |
| Dependency policy | PARTIAL | deny.toml:5 — "all-features = true"; deny.toml:87 — "wildcards = "deny""; deny.toml:96 — "unused-allowed-source = "deny""; mise.toml:268 — "depends = ["fmt", "lint", "test", "doc", "deny"]"; tasks.md > 3. The Rust tests that go away — "Review alone covers the scenario "The policy file holds the policy"." | The code holds: deny.toml has every setting of the scenario, and the task check runs deny. The gap is the test. No test fails when a setting is loosened, for example with unused-allowed-source back to its default, because `mise run deny` then still passes. The approved table drops the old test (row 11) and tasks.md leaves the scenario to review, with no proof task. The operator must accept that, or a test must read these settings. | 3 |
| One list of paths has no exceptions | MET | hk.pkl:6 — "local skippedPaths = List("; hk.pkl:116 — "pathspecs("exclude,glob", skippedPaths)"; .github/workflows/ci.yml:78 — "- '**'"; .github/workflows/ci.yml:146 — "sparse-checkout: \|"; scripts/test_config.py:67 — "assert yaml.safe_load(filters) == {"rust": ["**", *excluded]}"; scripts/test_config.py:70 — "assert checkout["sparse-checkout"].splitlines() == ["/*", *excluded]"; design.md > Not covered — "A pattern that is wrong in all three lists in the same way. Only a review finds it." |  | 3 |
| A pull request runs the Rust check on macOS only where the platform can matter | PARTIAL | scripts/rust_systems.py:61 — "if not name.startswith(KNOWN_FOLDERS):"; .github/workflows/ci.yml:136 — "${{ fromJSON(needs.affected.outputs.macos == 'false'"; scripts/test_rust_systems.py:159 — "def test_a_build_file_needs_macos(ask: Callable, path: str) -> None:"; scripts/test_config.py:82 — ""macos": "${{ steps.systems.outputs.macos != 'false' ""; tasks.md > 4. The skipped paths — "Review alone covers "The job rust follows the decision about the systems"." | The code holds, and the tests of rust_systems.py prove the first six scenarios. The gap is the scenario "The job rust follows the decision about the systems". test_ci_skips_rust_by_the_decision_only checks the output macos of the job affected, but no test reads strategy.matrix.os of the job rust. If that expression gave Linux only for each answer, every test would still pass. Either the operator accepts review alone, or that test also compares the matrix expression. | 3 |
| Git hooks call the tasks | PARTIAL | hk.pkl:86 — "check = "mise run test:scripts""; hk.pkl:91 — "check = "mise run test:config""; hk.pkl:100 — "["secrets"] = (Builtins.gitleaks) { scan = "staged" }"; hk.pkl:106 — "["conventional"] = Builtins.check_conventional_commit"; hk.pkl:117 — "check = "mise run check""; tasks.md > 2. The tests that move — "Review alone covers the scenarios "The hook file wires the tasks", "The hook file wires the new checks"" | The code holds: hk.pkl has each step, hook and glob of the three scenarios. The gap is the test. test_config.py reads only the hk pins and skippedPaths of hk.pkl, and `mise run hooks:check` still passes if a step such as config is removed. The approved table drops the old test (row 12), and there is no proof task. The operator must accept review alone, or a test must read the steps. | 3 |
| The main branch requires one check | PARTIAL | .github/rulesets/main.json:40 — ""context": "ci-ok""; .github/workflows/ci.yml:230 — "name: ci-ok"; .github/workflows/ci.yml:232 — "needs: [affected, rust, docs, hooks, commits]"; scripts/test_config.py:92 — "assert set(aggregate["needs"]) == set(jobs) - {"ci-ok"}"; scripts/test_rust_check.py:267 — "assert contexts == [rust_check.REQUIRED_CHECK]" | The code holds, and test_ci_ok_covers_every_job proves the two scenarios about the aggregate check. The gap is "The ruleset names the aggregate check". test_the_script_asks_for_the_required_check ties the ruleset to the constant ci-ok, but no test reads the `name` of the job ci-ok, which is what GitHub reports. With `name: all-ok` in ci.yml, every test still passes. One assertion that compares that name with the ruleset closes it, or the operator accepts review alone (row 19 of the table). | 3 |
| The repository holds no signing identity | MET | mise.toml:55 — "identity="${MU_SIGN_IDENTITY:-}""; mise.toml:85 — "echo "mu is not signed, $unsigned" >&2"; crates/mu-cli/tests/build_task.rs:142 — "assert_eq!(calls[0][1..3], ["--sign", identity], "{value:?}");"; crates/mu-cli/tests/build_task.rs:177 — "assert_eq!(workspace.calls("codesign"), Vec::<Vec<String>>::new());"; scripts/test_config.py:52 — "assert re.findall(rf"(?:{kinds}):[ \\t]*[^\\s\\"'].*", text) == []" |  | 3 |
| A task checks the change notes | MET | mise.toml:156 — "*) echo "$note: the name of a change note ends in .yaml" >&2; exit 1 ;;"; mise.toml:171 — "changie merge --dry-run \| diff - CHANGELOG.md"; mise.toml:16 — "changie = "1.27.0""; scripts/test_change_notes.py:60 — "assert answer.returncode == 0, answer"; scripts/test_change_notes.py:90 — "assert reason in answer.stdout + answer.stderr" |  | 3 |
| The crate of the screen rules links no terminal crate | MET | crates/mu-model/Cargo.toml:14 — "[dependencies]"; crates/mu-cli/tests/workspace_boundary.rs:1185 — ".filter(\|library\| links(&graph, "mu-model", library))"; crates/mu-cli/tests/workspace_boundary.rs:1187 — "assert_eq!(linked, Vec::<&str>::new());" |  | 3 |
| The released terminal client depends on two crates of the workspace | MET | crates/mu-tui/Cargo.toml:21 — "mu-config = { path = "../mu-config" }"; crates/mu-tui/Cargo.toml:34 — "mu-client = { path = "../mu-client" }"; crates/mu-cli/tests/workspace_boundary.rs:50 — "("mu-tui", &["mu-config", "mu-model"]),"; crates/mu-cli/tests/workspace_boundary.rs:771 — "assert_eq!(violations(support::repo_root()), vec![]);" |  | 3 |
| CI runs the live tests for the changes that can break them | PARTIAL | .github/workflows/games.yml:10 — "- crates/mu-server/tests/games/**"; .github/workflows/games.yml:35 — "- cron: "0 6 * * 1""; .github/workflows/games.yml:36 — "workflow_dispatch:"; .github/workflows/games.yml:49 — "runs-on: ubuntu-latest"; .github/workflows/games.yml:58 — "- run: mise run test:games"; .github/rulesets/main.json:40 — ""context": "ci-ok""; scripts/test_config.py:117 — "assert [path for path in paths if not any(repo.glob(path))] == []"; scripts/test_rust_check.py:267 — "assert contexts == [rust_check.REQUIRED_CHECK]" | The code holds in full; only test proof is missing. No test at head fails if games.yml loses its schedule, its start by hand or a named path, runs on another system, or runs another task. No proof task covers these steps, so no row can be post-merge. The gap is a recorded choice and no oversight: the owner approved the drop of these tests (table.md rows 34, 35 and 37, D1), and task 2.1 names review alone. The grade follows the rule that a scenario with no failing test is PARTIAL at most. The operator must decide: accept review alone for these scenarios, or ask for tests of the runner, the run step, the schedule and the start by hand. | 3 |
| A change of a release file starts a dry run | PARTIAL | .github/workflows/release-start.yml:10 — "tags: ["v*"]"; .github/workflows/release-start.yml:18 — "- .github/workflows/release*.yml"; .github/workflows/release-start.yml:36 — "if: github.event_name == 'push' \|\| github.event.pull_request.head.repo.full_name == github.repository"; .github/workflows/release-start.yml:51 — "RELEASE_TAG: ${{ github.event_name == 'push' && github.ref_name \|\| 'dry-run' }}"; mise.toml:352 — "until gh run watch "$run" --exit-status --compact --interval 30; do"; scripts/test_release_config.py:342 — "assert [path for path in paths if not any(repo.glob(path))] == []"; scripts/test_release_config.py:356 — "assert start["if"] == f"{push} \|\| {head}.repo.full_name == github.repository""; scripts/test_release_gate.py:167 — "assert wait[:4] == ["run", "watch", "4217", "--exit-status"]"; tasks.md > 2. The tests that move — "Review alone covers the tag and the content of that list." | The code holds in full. Only a test is missing: in the scenario "The files that start a dry run", no test fails when the tag filter `v*` changes, or when a path such as `mise.toml` leaves the list. The test proves only that the list is not empty and that each listed path exists. Tasks 2.2 and row 71 of table.md leave the rest to review on purpose, with the approval of the owner. The operator can accept that, or ask for a test of the tag and of the content of the list. | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The workspace as it is | [{"file":"crates/mu-cli/tests/workspace_boundary.rs","test":"real_workspace_has_no_violation"}] | covered | pass | 3 |
| The client library links no transport library | [{"file":"crates/mu-cli/tests/workspace_boundary.rs","test":"mu_client_links_no_network_transport"}] | covered | pass | 3 |
| The policy file holds the policy |  | missing | not-run | 3 |
| The copies of the list are equal | [{"file":"scripts/test_config.py","test":"test_one_path_list_decides_the_skip"}] | partial | pass | 3 |
| Rust files with no platform condition | [{"file":"scripts/test_rust_systems.py","test":"test_a_file_that_cannot_differ_needs_no_macos"}] | covered | pass | 3 |
| A Rust file with a platform condition | [{"file":"scripts/test_rust_systems.py","test":"test_a_platform_condition_needs_macos"}] | covered | pass | 3 |
| A platform condition that the pull request removes | [{"file":"scripts/test_rust_systems.py","test":"test_a_removed_condition_needs_macos"}] | covered | pass | 3 |
| A build file | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"}] | covered | pass | 3 |
| A file outside the known folders | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"}] | covered | pass | 3 |
| An uncertain answer | [{"file":"scripts/test_rust_systems.py","test":"test_a_doubt_needs_macos"}] | covered | pass | 3 |
| The job rust follows the decision about the systems | [{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"}] | partial | pass | 3 |
| The hook file wires the tasks |  | missing | not-run | 3 |
| The hook file wires the new checks |  | missing | not-run | 3 |
| The explicit hook keeps the top-level steps |  | missing | not-run | 3 |
| The ruleset names the aggregate check | [{"file":"scripts/test_rust_check.py","test":"test_the_script_asks_for_the_required_check"}] | partial | pass | 3 |
| The aggregate check covers every job | [{"file":"scripts/test_config.py","test":"test_ci_ok_covers_every_job"}] | covered | pass | 3 |
| The aggregate check accepts a decided skip only | [{"file":"scripts/test_config.py","test":"test_ci_ok_covers_every_job"}] | covered | pass | 3 |
| The source of the identity | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_takes_the_identity_from_outside"},{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_signs_with_the_identifier"}] | covered | pass | 3 |
| The task reports an unsigned build | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_reports_an_unsigned_build"}] | covered | pass | 3 |
| No name of an identity | [{"file":"scripts/test_config.py","test":"test_mise_names_no_identity"}] | covered | pass | 3 |
| A good tree passes | [{"file":"scripts/test_change_notes.py","test":"test_the_notes_check_takes_a_good_tree"}] | covered | pass | 3 |
| A note with no body | [{"file":"scripts/test_change_notes.py","test":"test_the_notes_check_refuses_a_bad_tree"}] | covered | pass | 3 |
| A file with two notes | [{"file":"scripts/test_change_notes.py","test":"test_the_notes_check_refuses_a_bad_tree"}] | covered | pass | 3 |
| A note that Changie does not read | [{"file":"scripts/test_change_notes.py","test":"test_the_notes_check_refuses_a_bad_tree"}] | covered | pass | 3 |
| A changelog edited by hand | [{"file":"scripts/test_change_notes.py","test":"test_the_notes_check_refuses_a_bad_tree"}] | covered | pass | 3 |
| The crates that the screen rules link | [{"file":"crates/mu-cli/tests/workspace_boundary.rs","test":"mu_model_links_no_terminal"}] | covered | pass | 3 |
| The crates that the terminal client names | [{"file":"crates/mu-cli/tests/workspace_boundary.rs","test":"real_workspace_has_no_violation"}] | covered | pass | 3 |
| The triggers of the games workflow | [{"file":"scripts/test_config.py","test":"test_games_workflow_triggers"}] | partial | pass | 3 |
| The games workflow runs one task on Linux |  | missing | not-run | 3 |
| The games workflow blocks no merge | [{"file":"scripts/test_rust_check.py","test":"test_the_script_asks_for_the_required_check"}] | partial | pass | 3 |
| The files that start a dry run | [{"file":"scripts/test_release_config.py","test":"test_a_release_file_starts_a_dry_run"}] | partial | pass | 3 |
| A pull request publishes nothing | [{"file":"scripts/test_release_config.py","test":"test_a_pull_request_is_a_dry_run"}] | covered | pass | 3 |

### Not run

- The policy file holds the policy: Review alone covers it, as task 3.3 says. The run of the task deny passes with a looser policy too.
- The hook file wires the tasks: Review alone covers it, as task 2.1 says.
- The hook file wires the new checks: Review alone covers it, as the tasks 2.1 and 2.5 say.
- The explicit hook keeps the top-level steps: Review alone covers it, as task 2.1 says. No recorded run shows the plan of the hook pre-commit.
- The games workflow runs one task on Linux: No test reads the runner or the run step of games.yml. Row 35 of table.md drops the old test, and task 2.1 leaves the scenario to review alone. By a read of games.yml, the scenario holds.

## Verification runs

- exit 0: `npx --yes --package renovate -- renovate-config-validator --strict renovate.json` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py` (round 3)
- exit 0: `mise exec -- pytest scripts/test_release_config.py` (round 3)
- exit 0: `mise run test:scripts` (round 3)
- exit 0: `mise exec -- pytest scripts/test_change_notes.py scripts/test_client_task.py` (round 3)
- exit 0: `mise run hooks:check` (round 3)
- exit 0: `mise run lint` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked` (round 3)
- exit 0: `mise run deny` (round 3)
- exit 0: `mise run test:config` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_reports_an_unsigned_build)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_signs_with_the_identifier)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_takes_the_identity_from_outside)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=mu_client_links_no_network_transport)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=mu_model_links_no_terminal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=real_workspace_has_no_violation)'` (round 3)
- exit 0: `mise exec -- pytest scripts/test_change_notes.py::test_the_notes_check_refuses_a_bad_tree` (round 3)
- exit 0: `mise exec -- pytest scripts/test_change_notes.py::test_the_notes_check_takes_a_good_tree` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_ci_ok_covers_every_job` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_ci_skips_rust_by_the_decision_only` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_games_workflow_triggers` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_mise_names_no_identity` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_one_path_list_decides_the_skip` (round 3)
- exit 0: `mise exec -- pytest scripts/test_release_config.py::test_a_pull_request_is_a_dry_run` (round 3)
- exit 0: `mise exec -- pytest scripts/test_release_config.py::test_a_release_file_starts_a_dry_run` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_the_script_asks_for_the_required_check` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_build_file_needs_macos` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_doubt_needs_macos` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_file_that_cannot_differ_needs_no_macos` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_platform_condition_needs_macos` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_removed_condition_needs_macos` (round 3)

## Dropped

None.

## Lens notes

- verify: Three comments still say that CI skips the Rust check for a change of only text, but the skipped paths now also hold scripts and workflows: mise.toml:330, scripts/rust_check.py:8 and scripts/merged_base.py:11. No task or decision names these comments, and they change no behaviour.
- verify: Several tests of scripts/test_config.py and scripts/test_release_config.py compare a workflow with fixed values. The approved table and D1 choose them, so they are no finding here.
- verify: test_a_cancelled_run_leaves_nothing_behind sends the signal from the stand-in for the request to Apple. The script sets its trap and its flag before it starts that request, so no order of events was found in which the test fails with correct code.
- verify: The four PARTIAL grades are gaps of tests only. For each one the code at head does what the requirement states. The owner approved the dropped tests in table.md (rows 10, 11, 12 and 19), and tasks.md says that review alone covers these scenarios, but neither a proof task nor the part Not covered of design.md names them, so the grade rule gives PARTIAL. The decision is the operator's.
- verify: The tests of test_config.py and test_release_config.py that compare workflow expressions with literals were not reported as not-our-code. The workflows are configuration that the project owns and runs, and the owner approved each of these tests in table.md.
- verify: The allowlist of workspace_boundary.rs also lets mu-tui name mu-config or mu-model in [dev-dependencies], which the THEN of "The crates that the terminal client names" excludes. The requirement sentence still holds, and the manifest at head names neither one there.
- verify: The comment at mise.toml:329 still says that CI skips the Rust check for a commit of only text. After this change CI also skips it for scripts, packaging and workflows of a release. The behaviour is right, only the comment is old.
- verify: The read checks of tasks.md and the documentation pages belong to batch 1 and were not judged here.
- verify: The new step of the scenario, that each path names a file or a directory, holds and has a test that can fail: test_games_workflow_triggers compares the list with the tree. Run 2 passed it.
- verify: The trigger list of games.yml was read against each group that the scenario names, and no group is missing. The change does not edit games.yml.
- verify: Decisions D1, D2 and D3 hold for the games workflow: the test keeps its name with test_ in front, stands in test_config.py and uses the fixtures workflow and repo.
- verify: This batch also read the new tests of the release tasks (gate, verify, licenses, sign, prove), test_release_config.py, test_change_notes.py, test_client_task.py and the changed parts of test_release_tap.py, test_homebrew_cask.py and test_rust_check.py, and found no false test. Task 2.3 covers no requirement, so no batch grades its tests.
- verify: This batch did not read the changes in workspace_boundary.rs, support/mod.rs, test_rust_systems.py and the pages. They belong to the requirements and the read checks of the batches 1 and 2.
- verify: The code of release-start.yml holds the whole requirement at head. The PARTIAL grade comes only from the two THEN lines with no test, which the approved table drops on purpose. A new test of them would go against row 71 of table.md and D1, so the operator decides whether review alone is enough here.
- verify: test_a_pull_request_is_a_dry_run compares expressions of a workflow with fixed texts. It is not reported as not-our-code, because the workflow is the code of the project that produces the THEN, and an edit of its condition or its tag makes the test fail.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`cargo-deny` refuses a fork in its list of sources that no crate uses."] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | The new rule of the dependency policy, that an allowed fork which no crate uses fails, has no requirement. The spec has the requirement "Dependency policy", and the delta does not touch it. D7 and task 3.3 build the setting, and task 3.3 covers none. |
| R-2 | 1 | 3 | blocker | deviates-design | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A commit that changes a workflow, `hk.pkl` or `Cargo.lock` runs the new task `test:config`"] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | scope? in-change 0.85; severity? should-fix 0.60 | The new task test:config and its hook step have no requirement. The delta writes "Git hooks call the tasks" again with the list of the tasks that the hook before a commit calls, and the list holds neither test:config nor test:scripts. D5 and task 2.5 build the step, and task 2.5 covers none. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`mise.toml` installs PyYAML beside pytest, because the tests read workflows. `renovate.json` gets a rule that updates this pin."] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | The item about the PyYAML pin and its Renovate rule has no requirement and no read check. D4 and the tasks 1.1 and 1.2 build it, so only the item stands in the wrong place: a pin is a means of the tests and no behaviour. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"so do the two review instructions of CodeRabbit about tests and the comments that name a dropped test"] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | No read check covers the two CodeRabbit instructions. Task 4.3 orders the edit, but its read checks name four pages only. One instruction calls a workflow a file outside the skipped paths, which is false after the change for each workflow but ci.yml. |
| R-5 | 1 | 3 | should-fix | deviates-design | unmet-requirement | ["artifact",["design.md","D7: A tool takes the place of six tests"],"\| `each_action_of_a_release_has_a_commit`, `the_limits_of_the_token` \| `mise run lint:actions` \|"] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | scope? in-change 0.71 | `mise run lint:actions` does not enforce the limits of the app token that the dropped test `the_limits_of_the_token` holds. A run of its zizmor command on edited copies of release-tap.yml passed with status 0 for another repository plus `permission-workflows: write`, and for no `repositories` line. It failed only with no `permission-` input at all. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I5: A workflow of a release shows its secrets to the two steps that need them, and to no other."] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | I5 speaks of each workflow of a release, but the tests to move read a fixed list of five files. A new `release-<name>.yml` that names a signing secret passes `test_one_job_names_the_secrets` and `test_one_step_names_the_key_of_the_app`. The new pattern `release*.yml` also skips the Rust check for that file. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: The files that start a dry run"],"each path in that list names a file or a directory of the repository"] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | The new THEN step holds for each path of the list, but the Rust test to move leaves out the one path with a star in a file name, `.github/workflows/release*.yml`. Task 2.2 says that the moved test covers each path and does not name this case. A port as it is passes when that pattern matches no file. |
| R-8 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The shared parts are fixtures in `conftest.py`"],"`workflow` reads a workflow with the `BaseLoader` of PyYAML."] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | D2 splits the release tests into files, and test_release_verify.py and test_release_sign.py both need the signing identifier. D3 shares only three fixtures, so the one Rust constant becomes several Python literals beside the one in test_homebrew_cask.py. |
| R-9 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D2: One file for each task of a release, and two files for the configuration"],"`release:crates`, `release:licenses` and `release:sbom`"] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | severity? suggestion 0.65 | The two target names of a release are shared constants of one Rust file. D2 splits their users over several Python files, and the design names no shared place for them. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: The approved table decides about each test"],"Three moved tests check less than before."] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | severity? should-fix 0.66 | pap-5: D1 says that three moved tests check less than before, but a fourth does too. The Rust test one_path_list_decides_the_skip compares skippedPaths with a fixed list, and the moved one compares only the three copies. So the goal "apart from the three that D1 names" is not true.; ped-4: A pattern that is wrong in all three lists at once passes the moved `test_one_path_list_decides_the_skip`, while the Rust test of today also compares the list with fixed patterns. So a fourth moved test checks less than before, and neither D1 nor `## Not covered` says so. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D9: The pages and the instructions follow the change"],"The pages about the build, the scripts, the review and the change notes state the longer list"] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | severity? should-fix 0.78 | D9 lists four Contributing pages, but the decision page client-layers.md names two tests that rows 144 and 151 drop: tui_to_client_fails and client_to_rustls_fails. Only the general sentence of task 4.3 about pages that name a dropped test can find it. |
| R-12 | 1 | 3 | note | in-change |  | ["path","scripts/test_release_tap.py",13] | resolved | resolved in round 3 from fixed a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | severity? suggestion 0.64 | The repository root expression already stands in several tests of scripts/, and the new test files need it too. D3 names no shared fixture for it, while the Rust tests had one helper. |
| R-13 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Dependency policy"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'Dependency policy' is PARTIAL: The code holds: deny.toml has every setting of the scenario, and the task check runs deny. The gap is the test. No test fails when a setting is loosened, for example with unused-allowed-source back to its default, because `mise run deny` then still passes. The approved table drops the old test (row 11) and tasks.md leaves the scenario to review, with no proof task. The operator must accept that, or a test must read these settings. |
| R-14 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A pull request runs the Rust check on macOS only where the platform can matter"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'A pull request runs the Rust check on macOS only where the platform can matter' is PARTIAL: The code holds, and the tests of rust_systems.py prove the first six scenarios. The gap is the scenario "The job rust follows the decision about the systems". test_ci_skips_rust_by_the_decision_only checks the output macos of the job affected, but no test reads strategy.matrix.os of the job rust. If that expression gave Linux only for each answer, every test would still pass. Either the operator accepts review alone, or that test also compares the matrix expression. |
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Git hooks call the tasks"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'Git hooks call the tasks' is PARTIAL: The code holds: hk.pkl has each step, hook and glob of the three scenarios. The gap is the test. test_config.py reads only the hk pins and skippedPaths of hk.pkl, and `mise run hooks:check` still passes if a step such as config is removed. The approved table drops the old test (row 12), and there is no proof task. The operator must accept review alone, or a test must read the steps. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The main branch requires one check"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'The main branch requires one check' is PARTIAL: The code holds, and test_ci_ok_covers_every_job proves the two scenarios about the aggregate check. The gap is "The ruleset names the aggregate check". test_the_script_asks_for_the_required_check ties the ruleset to the constant ci-ok, but no test reads the `name` of the job ci-ok, which is what GitHub reports. With `name: all-ok` in ci.yml, every test still passes. One assertion that compares that name with the ruleset closes it, or the operator accepts review alone (row 19 of the table). |
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"CI runs the live tests for the changes that can break them"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'CI runs the live tests for the changes that can break them' is PARTIAL: The code holds in full; only test proof is missing. No test at head fails if games.yml loses its schedule, its start by hand or a named path, runs on another system, or runs another task. No proof task covers these steps, so no row can be post-merge. The gap is a recorded choice and no oversight: the owner approved the drop of these tests (table.md rows 34, 35 and 37, D1), and task 2.1 names review alone. The grade follows the rule that a scenario with no failing test is PARTIAL at most. The operator must decide: accept review alone for these scenarios, or ask for tests of the runner, the run step, the schedule and the start by hand. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A change of a release file starts a dry run"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'A change of a release file starts a dry run' is PARTIAL: The code holds in full. Only a test is missing: in the scenario "The files that start a dry run", no test fails when the tag filter `v*` changes, or when a path such as `mise.toml` leaves the list. The test proves only that the list is not empty and that each listed path exists. Tasks 2.2 and row 71 of table.md leave the rest to review on purpose, with the approval of the owner. The operator can accept that, or ask for a test of the tag and of the content of the list. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .coderabbit/instructions/no-rust-for-text.md | f6b2a438fd71b3f665ac28a98b7f251545fe89b9 | sha256:b6ad5e26d4376a47f524a19c208a622d1d44c0e45cbefaa8d015bc9bed284cae |
| .coderabbit/instructions/no-test-of-text.md | 65052bc71966b2aaad93623256498b13dd11cf27 | sha256:0110cce218ca7bdefb0cc7b4540c957355933baf043467dbdf07607a5c0ad63b |
| .github/workflows/ci.yml | 5aaa397f148a4ccf206afc5323798d48b363d180 | sha256:bf030a3108b6fa9bd7753edc66bc798af59cffd8ec9ccd835f6707c0017409ac |
| Cargo.lock | 70c9388e6af92571f050a9fa8254c03a3a2c7cb4 | sha256:da9c7d6a3d196bf4645afece5b6c26bb8a8626e5549b82f7c84fa73c87231350 |
| Cargo.toml | 0a604ce0f9ef555e4d33acadf738cd0b22d031fb | sha256:a5219efc69c13917f4e0c8b38a71d0f7bcb507ebaf19a1d18d0673d7922cf618 |
| crates/mu-cli/Cargo.toml | 5a151a81b91c66f031eeb79fec07c32dfcb3c646 | sha256:2ace0d5f5c8fd1cc32a662714869a6b8fbcbd4f815cd280aba483da6533a8b6b |
| crates/mu-cli/tests/changelog.rs | absent | sha256:031cf2549007977bca40457893f94f227498294ed8a489c2d01160c281a5e402 |
| crates/mu-cli/tests/client_task.rs | absent | sha256:202a9b69db1aa9facc88b793cdcf0a3f555a0287d1470aacd3d5ec0407d5c4ac |
| crates/mu-cli/tests/release_tasks.rs | absent | sha256:181684608d9fefd877d9387687d6a8065c066c48ac741965e77fda79fdf0b5ff |
| crates/mu-cli/tests/repo_config.rs | absent | sha256:6741747b9f42a2050668946cdd165c80a025d88b107308c5ba1491d0df65ea18 |
| crates/mu-cli/tests/support/mod.rs | 8202af734fcefcce83f68a2bf77269cf2305d458 | sha256:235aee64fd9e6e64482c8e70262d3a4f6358e717ea5341cc6bdae4f4b8a2c9be |
| crates/mu-cli/tests/workspace_boundary.rs | 9cc142e7bd0c13879a870e0adcb05dc5f0e60375 | sha256:701430ee2f0bb21e099be40c59ed73e1bc534b9577ac9ca89c5b19ee9bccfd50 |
| deny.toml | bcff70d5b457bee2d195674e4b27b098ac706875 | sha256:9da641b8fab3bc1851d79a27ddcb11869989f2214d9fd448e1bc037980547f78 |
| dist-workspace.toml | 16450bb72eb6a33be639eeb3a0ef72c3cfec1c28 | sha256:bf69e7c8a6d4ec09755b51a5556d72bd15f097d9abbcccbb77b632d4064c8bb4 |
| docs/src/content/docs/contributing/build.md | 6030ca6a542c54869db4a86f1871468757d4cc0a | sha256:d2c5ac86cf47d733a5134e09971cc45e6fe7445063ad56c88f20201cb6ffcfcd |
| docs/src/content/docs/contributing/changelog.md | 8b9b0f9125eb4221a5b67d0b98e47689842d2400 | sha256:22765535f28188fd60203e856a369076c86f8aee06c00ec40798e74ed8f2f577 |
| docs/src/content/docs/contributing/review.md | 5c08adf7daff30780b8ac4e0b590dc572786800c | sha256:91fe71efb817cbeed7d8b45bbeff106354be0db3fa08f9ce337614981299e609 |
| docs/src/content/docs/contributing/scripts.md | d0918306e207ff86458fe01fd268befde5137fe5 | sha256:195d0d8c6b1b64c4ea657bd5be076754a1a0457481f2cd49d161616637ad551b |
| docs/src/content/docs/decisions/client-layers.md | 416954f2bf183a071158e969b7e0cbe72acbce69 | sha256:a98072cc3e66a72de915d170764645883db1827289623078a8c3fa9ec0b73cc1 |
| hk.pkl | 19e60f3d5c08b4a75d5a46b43db64db2f6cca25d | sha256:8a298403df16ab311a2f1dc39290cf67c6e8e3a49a1771aad9d0e4a484326fd3 |
| mise.toml | b9da8a588f734f17c98220c8c85f8df941bc407e | sha256:61bf608bccdd054411038b55197ed06b25a3d0ef0984543e9ea2dd089ba2a962 |
| openspec/changes/config-tests-to-pytest/.openspec.yaml | d8de5dd7b11a83dec6a24eeb83441363b94e44ca |  |
| openspec/changes/config-tests-to-pytest/clarify.md | d93173073d4b00b3aac64cb50710eaace43959ec |  |
| openspec/changes/config-tests-to-pytest/design.md | a1704b160ac7ef5c6ce29c9d088375c388c1235d |  |
| openspec/changes/config-tests-to-pytest/explore.md | 6fb487f0761b0aeae0daae2e9cce76357f2a5ab7 |  |
| openspec/changes/config-tests-to-pytest/proposal.md | 0f07060f11ec96b9f3ac0659737b5c0329a758dd |  |
| openspec/changes/config-tests-to-pytest/specs/client-connection/spec.md | 5f225dd69589c4381460efdaf709eb4e5226678e |  |
| openspec/changes/config-tests-to-pytest/specs/developer-workflow/spec.md | decb2a1e2ccf8840242d4826849257f308e521d2 |  |
| openspec/changes/config-tests-to-pytest/specs/live-games/spec.md | 68dcce2de6d8aba29cd60f5d7ff75d6e107bebcb |  |
| openspec/changes/config-tests-to-pytest/specs/release/spec.md | f27aa1bb64dd0295ebacc0ba2023980c6e52403c |  |
| openspec/changes/config-tests-to-pytest/table.md | d4e1f0f41dd3c9996920b8c3e4e5a9b8400c0c39 |  |
| openspec/changes/config-tests-to-pytest/tasks.md | sha256:a05d43b99ca2d4b21453746dbf8e6749de6218ce93594b399e979d968211f542 |  |
| openspec/config.yaml | 01ec72927733ceb95a0c8cb853808b78aa363be0 | sha256:f9e5c5a34c01ccc1502837c3de768b04ba222411f78365bf03867841baee2b79 |
| openspec/review.json | absent |  |
| renovate.json | e21f2f07648f22e96a51caca45f1aee8b87f056d | sha256:cfcd7c23eec974d295079b6933efa7a263a6fa556ea6df4f5f9602364b84686b |
| scripts/conftest.py | a15faa6024f15ee37c5ed6d4953634690d2948b2 | sha256:d4920824ea15f4806731a0adc3f2fbf2494b8ce0840002941005c88435f29425 |
| scripts/rust_systems.py | 330e075fc3d93a20772e849d2388bac351d3eebc | sha256:96abd2b9eac14ba9ea394e4401790f7b4b1f329637b7193f3c83ad172ae1d026 |
| scripts/test_change_notes.py | bfa13a85459f343e3ae5223917413083cb05742f | sha256:5f302ca42f10899cd4a5db08ead183d6e4467eca420dc4aba22d8d4a593ace10 |
| scripts/test_client_task.py | 0467bd118d4e4c937a3456142c252691a1ab3f7a | sha256:ed2f02c77a1696a3d6a73d739562b8bbd3c2fa7658e43c640d160dd59a185fc9 |
| scripts/test_config.py | 988031457866632b85b9e78bc045c7e07af89cc8 | sha256:679ec69a00ea0be9dccfec0f3558f85251780553b97f62cefa3fe64e2d219808 |
| scripts/test_homebrew_cask.py | 086c7121dc262557b0eae9e1352e2b155a198392 | sha256:6b14088903ce4201e8cac7af5928ea08a44e3941c0393f86e8bf1f80b8968e99 |
| scripts/test_release_config.py | da04f268b83f447221f584c59b9377c714430689 | sha256:8f5dfa934760a3efafc39bc8642e12c1bd9ab2f82fb2060efb3881cbbbe145c0 |
| scripts/test_release_gate.py | 186dc6c5e40317035ed3ae0fa99d9d2f7f7554f9 | sha256:9d33f28f1241886212421c23f901ba6beac556331cf26e644b0bf820a4a7a4ab |
| scripts/test_release_licenses.py | 81f3e8d14b4bc907f80a40482b2715b4a47acf19 | sha256:83561cbded36db0a2b72fff00aff187c912459a416de4b84c553a70502567eca |
| scripts/test_release_prove.py | 32e899dde7af71eebce4a3da1d98344c986c83ae | sha256:e7d9f975b3d4965ea2a82927c6d3853b86a68a20cb6f1589104ea853e88e4903 |
| scripts/test_release_sign.py | 689005d23c48b0785cdcdef0f5c0e4fe5b694803 | sha256:895fd365b19a7b0c2df423a54fdd14e8713c6c2696244daf78566601a501416d |
| scripts/test_release_tap.py | 446fa809cadfda9b625a62b807a8149ebd07ac0b | sha256:c7994cd13f805928abefa19298fb19f0401da01e3537d28a2bed85676e07b11c |
| scripts/test_release_verify.py | 7b5e0af2817c5fa8d4ec6d7076477017bbe3618b | sha256:08bae4ac306cb1c7de54796faa0b2fc0c85b97e99194490a909a62d4126c0058 |
| scripts/test_rust_check.py | 07f5728688de803345fe3d70916ec9643a36780a | sha256:794d9039394aaac2670924003840f77f5387102e8d459efab3569b7e664aa383 |
| scripts/test_rust_systems.py | 158c22fcd2d18267b090bb5ccb5b6b9b908c258d | sha256:bd9c6b435592047877e0adf5952a4ff3268535a1f29739078dd159d1295cf1cc |

## Plan review (2026-12-30)

Verdict approve at head b713c83363db3ed795740016d7ec73e9ceaff981.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
