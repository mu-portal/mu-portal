---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-30T19:29:24+00:00
head: 3fdc7c2356d9561451f62a4d453a80490f7e5385
round: 4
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

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-13 | verify | blocker | the requirement 'Dependency policy' is PARTIAL: The code holds the whole sentence and the scenario. Only the test is missing: no test fails if a setting of deny.toml is loosened, because `mise run deny` then still passes. The owner accepted review alone for "The policy file holds the policy" (design.md, Not covered; prior row R-13, accepted). Nothing changed since that decision, so no fix is asked for. | review > requirement — "Dependency policy" |
| R-14 | verify | blocker | the requirement 'A pull request runs the Rust check on macOS only where the platform can matter' is PARTIAL: The code holds, and tests prove the first six scenarios. Only one test is missing: no test reads the matrix of the job rust, so an expression that always gives Linux only passes each test. The owner accepted review alone for "The job rust follows the decision about the systems" (design.md, Not covered; prior row R-14, accepted). Nothing changed since that decision, so no fix is asked for. | review > requirement — "A pull request runs the Rust check on macOS only where the platform can matter" |
| R-15 | verify | blocker | the requirement 'Git hooks call the tasks' is PARTIAL: By a read, hk.pkl holds each step, hook and glob of the scenarios. Only the tests are missing: test_config.py reads the hk pins and skippedPaths of hk.pkl and no step, so a removed step passes each test. The owner accepted review alone for the three scenarios (design.md, Not covered; prior row R-15, accepted). No recorded run shows the plan of `hk run pre-commit --all --plan`. No fix is asked for. | review > requirement — "Git hooks call the tasks" |
| R-16 | verify | blocker | the requirement 'The main branch requires one check' is PARTIAL: The code holds, and test_ci_ok_covers_every_job proves the two scenarios about the aggregate check. Only one test is missing: no test compares the `name` of the job ci-ok with the ruleset, so another name there passes each test. The owner accepted review alone for "The ruleset names the aggregate check" (design.md, Not covered; prior row R-16, accepted). Nothing changed since that decision, so no fix is asked for. | review > requirement — "The main branch requires one check" |
| R-17 | verify | blocker | the requirement 'CI runs the live tests for the changes that can break them' is PARTIAL: The code holds in full; only test proof is missing. No test fails if games.yml loses its schedule, its start by hand or a named path, runs on another system, or runs another task, and no proof task covers these. This is the same gap as R-17, which the owner accepted. design.md now records that acceptance under Not covered. No code, spec or test needs a change unless the owner takes the acceptance back. | review > requirement — "CI runs the live tests for the changes that can break them" |
| R-18 | verify | blocker | the requirement 'A change of a release file starts a dry run' is PARTIAL: The code holds in full, read at this head: the tag filter, each kind of file in the list, the tag `dry-run`, the refusal of a fork and the wait. Only a test is missing, in the scenario "The files that start a dry run": no test fails when the tag filter `v*` changes, or when a path such as `mise.toml` leaves the list. No proof task covers it. This is the accepted row R-18 with no new evidence. The owner accepted review alone for this scenario, and design.md records that under Not covered. The record changes no test, so the grade stays PARTIAL, and no fix of the code is needed. | review > requirement — "A change of a release file starts a dry run" |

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
| 4 | implementation | retry | 3fdc7c2356d9561451f62a4d453a80490f7e5385 | cc9c11d0fc0e3cee1865d0551e0a1c731e407d0d6ad322fcad9e575beb275b72 | c6c63ad03549 | approve-with-notes | 0 | 6 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The client library links no network transport | MET | crates/mu-client/Cargo.toml:28 — "connectrpc = { workspace = true }"; Cargo.toml:53 — "connectrpc = { version = "0.10.0", default-features = false, features = ["; crates/mu-remote/src/transport.rs:125 — "impl ApiTransport for RemoteTransport {"; crates/mu-cli/tests/workspace_boundary.rs:771 — "assert_eq!(violations(support::repo_root()), vec![]);"; crates/mu-cli/tests/workspace_boundary.rs:1206 — ".filter(\|library\| links(&graph, "mu-client", library))"; crates/mu-cli/tests/workspace_boundary.rs:1208 — "assert_eq!(linked, Vec::<&str>::new());" |  | 3 |
| Dependency policy | PARTIAL | deny.toml:5 — "all-features = true"; deny.toml:87 — "wildcards = "deny""; deny.toml:92 — "unknown-registry = "deny""; deny.toml:93 — "unknown-git = "deny""; deny.toml:96 — "unused-allowed-source = "deny""; mise.toml:287 — "depends = ["fmt", "lint", "test", "doc", "deny"]"; design.md > Not covered — "and accepted review alone for them after the implementation review" | The code holds the whole sentence and the scenario. Only the test is missing: no test fails if a setting of deny.toml is loosened, because `mise run deny` then still passes. The owner accepted review alone for "The policy file holds the policy" (design.md, Not covered; prior row R-13, accepted). Nothing changed since that decision, so no fix is asked for. | 4 |
| One list of paths has no exceptions | MET | hk.pkl:6 — "local skippedPaths = List("; hk.pkl:116 — "pathspecs("exclude,glob", skippedPaths)"; .github/workflows/ci.yml:78 — "- '**'"; .github/workflows/ci.yml:146 — "sparse-checkout: \|"; scripts/test_config.py:67 — "assert yaml.safe_load(filters) == {"rust": ["**", *excluded]}"; scripts/test_config.py:70 — "assert checkout["sparse-checkout"].splitlines() == ["/*", *excluded]"; design.md > Not covered — "A pattern that is wrong in all three lists in the same way. Only a review finds it." |  | 3 |
| A pull request runs the Rust check on macOS only where the platform can matter | PARTIAL | scripts/rust_systems.py:97 — "conditions = files_with_condition("HEAD") \| files_with_condition(base)"; .github/workflows/ci.yml:136 — "${{ fromJSON(needs.affected.outputs.macos == 'false'"; scripts/test_rust_systems.py:162 — "assert output == "macos=true\\n""; scripts/test_config.py:93 — ""macos": "${{ steps.systems.outputs.macos != 'false' ""; design.md > Not covered — "and accepted review alone for them after the implementation review" | The code holds, and tests prove the first six scenarios. Only one test is missing: no test reads the matrix of the job rust, so an expression that always gives Linux only passes each test. The owner accepted review alone for "The job rust follows the decision about the systems" (design.md, Not covered; prior row R-14, accepted). Nothing changed since that decision, so no fix is asked for. | 4 |
| Git hooks call the tasks | PARTIAL | hk.pkl:41 — "check = "mise run fmt""; hk.pkl:87 — "check = "mise run test:scripts""; hk.pkl:92 — "check = "mise run test:config""; hk.pkl:101 — "["secrets"] = (Builtins.gitleaks) { scan = "staged" }"; hk.pkl:107 — "["conventional"] = Builtins.check_conventional_commit"; hk.pkl:118 — "check = "mise run check""; hk.pkl:125 — "check = "mise run docs:check""; design.md > Not covered — "and accepted review alone for them after the implementation review" | By a read, hk.pkl holds each step, hook and glob of the scenarios. Only the tests are missing: test_config.py reads the hk pins and skippedPaths of hk.pkl and no step, so a removed step passes each test. The owner accepted review alone for the three scenarios (design.md, Not covered; prior row R-15, accepted). No recorded run shows the plan of `hk run pre-commit --all --plan`. No fix is asked for. | 4 |
| The main branch requires one check | PARTIAL | .github/rulesets/main.json:40 — ""context": "ci-ok""; .github/workflows/ci.yml:271 — "name: ci-ok"; .github/workflows/ci.yml:273 — "needs: [affected, rust, docs, hooks, commits]"; scripts/test_config.py:103 — "assert set(aggregate["needs"]) == set(jobs) - {"ci-ok"}"; scripts/test_rust_check.py:267 — "assert contexts == [rust_check.REQUIRED_CHECK]"; design.md > Not covered — "and accepted review alone for them after the implementation review" | The code holds, and test_ci_ok_covers_every_job proves the two scenarios about the aggregate check. Only one test is missing: no test compares the `name` of the job ci-ok with the ruleset, so another name there passes each test. The owner accepted review alone for "The ruleset names the aggregate check" (design.md, Not covered; prior row R-16, accepted). Nothing changed since that decision, so no fix is asked for. | 4 |
| The repository holds no signing identity | MET | mise.toml:55 — "identity="${MU_SIGN_IDENTITY:-}""; mise.toml:85 — "echo "mu is not signed, $unsigned" >&2"; crates/mu-cli/tests/build_task.rs:142 — "assert_eq!(calls[0][1..3], ["--sign", identity], "{value:?}");"; crates/mu-cli/tests/build_task.rs:177 — "assert_eq!(workspace.calls("codesign"), Vec::<Vec<String>>::new());"; scripts/test_config.py:52 — "assert re.findall(rf"(?:{kinds}):[ \\t]*[^\\s\\"'].*", text) == []" |  | 3 |
| A task checks the change notes | MET | mise.toml:156 — "*) echo "$note: the name of a change note ends in .yaml" >&2; exit 1 ;;"; mise.toml:171 — "changie merge --dry-run \| diff - CHANGELOG.md"; mise.toml:16 — "changie = "1.27.0""; scripts/test_change_notes.py:60 — "assert answer.returncode == 0, answer"; scripts/test_change_notes.py:90 — "assert reason in answer.stdout + answer.stderr" |  | 3 |
| The crate of the screen rules links no terminal crate | MET | crates/mu-model/Cargo.toml:14 — "[dependencies]"; crates/mu-cli/tests/workspace_boundary.rs:1185 — ".filter(\|library\| links(&graph, "mu-model", library))"; crates/mu-cli/tests/workspace_boundary.rs:1187 — "assert_eq!(linked, Vec::<&str>::new());" |  | 3 |
| The released terminal client depends on two crates of the workspace | MET | crates/mu-tui/Cargo.toml:21 — "mu-config = { path = "../mu-config" }"; crates/mu-tui/Cargo.toml:34 — "mu-client = { path = "../mu-client" }"; crates/mu-cli/tests/workspace_boundary.rs:50 — "("mu-tui", &["mu-config", "mu-model"]),"; crates/mu-cli/tests/workspace_boundary.rs:771 — "assert_eq!(violations(support::repo_root()), vec![]);" |  | 3 |
| CI runs the live tests for the changes that can break them | PARTIAL | .github/workflows/games.yml:10 — "- crates/mu-server/tests/games/**"; .github/workflows/games.yml:35 — "- cron: "0 6 * * 1""; .github/workflows/games.yml:36 — "workflow_dispatch:"; .github/workflows/games.yml:49 — "runs-on: ubuntu-latest"; .github/workflows/games.yml:58 — "- run: mise run test:games"; .github/rulesets/main.json:40 — ""context": "ci-ok""; scripts/test_config.py:128 — "assert [path for path in paths if not any(repo.glob(path))] == []"; scripts/test_rust_check.py:267 — "assert contexts == [rust_check.REQUIRED_CHECK]"; design.md > Not covered — "accepted review alone for them after the implementation review" | The code holds in full; only test proof is missing. No test fails if games.yml loses its schedule, its start by hand or a named path, runs on another system, or runs another task, and no proof task covers these. This is the same gap as R-17, which the owner accepted. design.md now records that acceptance under Not covered. No code, spec or test needs a change unless the owner takes the acceptance back. | 4 |
| A change of a release file starts a dry run | PARTIAL | .github/workflows/release-start.yml:10 — "tags: ["v*"]"; .github/workflows/release-start.yml:18 — "- .github/workflows/release*.yml"; .github/workflows/release-start.yml:36 — "if: github.event_name == 'push' \|\| github.event.pull_request.head.repo.full_name == github.repository"; mise.toml:371 — "until gh run watch "$run" --exit-status --compact --interval 30; do"; scripts/test_release_config.py:343 — "assert [path for path in paths if not any(repo.glob(path))] == []"; scripts/test_release_config.py:357 — "assert start["if"] == f"{push} \|\| {head}.repo.full_name == github.repository""; design.md > Not covered — "accepted review alone for them after the implementation review" | The code holds in full, read at this head: the tag filter, each kind of file in the list, the tag `dry-run`, the refusal of a fork and the wait. Only a test is missing, in the scenario "The files that start a dry run": no test fails when the tag filter `v*` changes, or when a path such as `mise.toml` leaves the list. No proof task covers it. This is the accepted row R-18 with no new evidence. The owner accepted review alone for this scenario, and design.md records that under Not covered. The record changes no test, so the grade stays PARTIAL, and no fix of the code is needed. | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The workspace as it is | [{"file":"crates/mu-cli/tests/workspace_boundary.rs","test":"real_workspace_has_no_violation"}] | covered | pass | 3 |
| The client library links no transport library | [{"file":"crates/mu-cli/tests/workspace_boundary.rs","test":"mu_client_links_no_network_transport"}] | covered | pass | 3 |
| The copies of the list are equal | [{"file":"scripts/test_config.py","test":"test_one_path_list_decides_the_skip"}] | partial | pass | 3 |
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
| The policy file holds the policy |  | missing | not-run | 4 |
| Rust files with no platform condition | [{"file":"scripts/test_rust_systems.py","test":"test_a_file_that_cannot_differ_needs_no_macos"}] | covered | pass | 4 |
| A Rust file with a platform condition | [{"file":"scripts/test_rust_systems.py","test":"test_a_platform_condition_needs_macos"}] | covered | pass | 4 |
| A platform condition that the pull request removes | [{"file":"scripts/test_rust_systems.py","test":"test_a_removed_condition_needs_macos"}] | covered | pass | 4 |
| A build file | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"}] | covered | pass | 4 |
| A file outside the known folders | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"}] | covered | pass | 4 |
| An uncertain answer | [{"file":"scripts/test_rust_systems.py","test":"test_a_doubt_needs_macos"}] | covered | pass | 4 |
| The job rust follows the decision about the systems | [{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"}] | partial | pass | 4 |
| The hook file wires the tasks |  | missing | not-run | 4 |
| The hook file wires the new checks |  | missing | not-run | 4 |
| The explicit hook keeps the top-level steps |  | missing | not-run | 4 |
| The ruleset names the aggregate check | [{"file":"scripts/test_rust_check.py","test":"test_the_script_asks_for_the_required_check"}] | partial | pass | 4 |
| The aggregate check covers every job | [{"file":"scripts/test_config.py","test":"test_ci_ok_covers_every_job"}] | covered | pass | 4 |
| The aggregate check accepts a decided skip only | [{"file":"scripts/test_config.py","test":"test_ci_ok_covers_every_job"}] | covered | pass | 4 |
| The triggers of the games workflow | [{"file":"scripts/test_config.py","test":"test_games_workflow_triggers"}] | partial | pass | 4 |
| The games workflow runs one task on Linux |  | missing | not-run | 4 |
| The games workflow blocks no merge | [{"file":"scripts/test_rust_check.py","test":"test_the_script_asks_for_the_required_check"}] | partial | pass | 4 |
| The files that start a dry run | [{"file":"scripts/test_release_config.py","test":"test_a_release_file_starts_a_dry_run"}] | partial | pass | 4 |
| A pull request publishes nothing | [{"file":"scripts/test_release_config.py","test":"test_a_pull_request_is_a_dry_run"}] | covered | pass | 4 |

### Not run

- The policy file holds the policy: No test reads deny.toml, and `mise run deny` still passes if a setting is loosened. design.md, Not covered, records that the owner accepted review alone.
- The hook file wires the tasks: No test reads the steps of hk.pkl. design.md, Not covered, records that the owner accepted review alone.
- The hook file wires the new checks: No test reads the steps of hk.pkl. design.md, Not covered, records that the owner accepted review alone.
- The explicit hook keeps the top-level steps: No test and no recorded run shows the plan of the hook. design.md, Not covered, records that the owner accepted review alone.
- The games workflow runs one task on Linux: No test reads runs-on or the run step of games.yml. design.md records under Not covered that the owner accepted review alone for this scenario.

## Verification runs

- exit 0: `npx --yes --package renovate -- renovate-config-validator --strict renovate.json` (round 4)
- exit 0: `mise exec -- pytest scripts/test_config.py` (round 4)
- exit 0: `mise exec -- pytest scripts/test_release_config.py` (round 4)
- exit 0: `mise run test:scripts` (round 4)
- exit 0: `mise exec -- pytest scripts/test_change_notes.py scripts/test_client_task.py` (round 4)
- exit 0: `mise run hooks:check` (round 4)
- exit 0: `mise run lint` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked` (round 4)
- exit 0: `mise run deny` (round 4)
- exit 0: `mise run test:config` (round 4)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_reports_an_unsigned_build)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_signs_with_the_identifier)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_takes_the_identity_from_outside)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=mu_client_links_no_network_transport)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=mu_model_links_no_terminal)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(=real_workspace_has_no_violation)'` (round 4)
- exit 0: `mise exec -- pytest scripts/test_change_notes.py::test_the_notes_check_refuses_a_bad_tree` (round 4)
- exit 0: `mise exec -- pytest scripts/test_change_notes.py::test_the_notes_check_takes_a_good_tree` (round 4)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_ci_ok_covers_every_job` (round 4)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_ci_skips_rust_by_the_decision_only` (round 4)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_games_workflow_triggers` (round 4)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_mise_names_no_identity` (round 4)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_one_path_list_decides_the_skip` (round 4)
- exit 0: `mise exec -- pytest scripts/test_release_config.py::test_a_pull_request_is_a_dry_run` (round 4)
- exit 0: `mise exec -- pytest scripts/test_release_config.py::test_a_release_file_starts_a_dry_run` (round 4)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_the_script_asks_for_the_required_check` (round 4)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_build_file_needs_macos` (round 4)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_doubt_needs_macos` (round 4)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_file_that_cannot_differ_needs_no_macos` (round 4)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_platform_condition_needs_macos` (round 4)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_removed_condition_needs_macos` (round 4)
- exit 0: `mise run lint:files` (round 4)

## Dropped

None.

## Lens notes

- verify: The four PARTIAL grades come only from scenarios without a test. For each one the owner accepted review alone, and the rows R-13 to R-16 are closed. The grading rule has no grade for an accepted gap, so the grade stays PARTIAL and no finding raises the rows again.
- verify: Each read check of task 4.3 holds at head, by a read of the seven documents. Each test that client-layers.md names exists.
- verify: D10 holds: each step of hk.pkl has its task in the job hooks. The exceptions are fmt, which is in the task check, and config, whose tests test:scripts runs.
- verify: That hk keeps the top-level steps beside an explicit pre-commit hook is behavior of hk. It was not confirmed here: only the comment in hk.pkl states it.
- verify: The code of the requirement holds in full at head, read line by line: games.yml has each path of the scenario, the weekly cron, workflow_dispatch, one job on ubuntu-latest with the one run step mise run test:games, and the ruleset requires ci-ok alone.
- verify: The missing test proof is the subject of the closed row R-17 (accepted). There is no new evidence against it, so this envelope raises no finding. Since that round, design.md lists the three scenarios under Not covered as accepted by the owner for review alone.
- verify: The grade stays PARTIAL because the grade rule gives MET only for a failing-capable test or a post-merge row for each scenario, and a recorded acceptance is neither. It is no request for more work.
- verify: The grade of 'A change of a release file starts a dry run' has the same cause as the accepted row R-18, and there is no new evidence. The code is right at this head. What changed since is that design.md, Not covered, now records the acceptance of the owner.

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
| R-13 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Dependency policy"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'Dependency policy' is PARTIAL: The code holds: deny.toml has every setting of the scenario, and the task check runs deny. The gap is the test. No test fails when a setting is loosened, for example with unused-allowed-source back to its default, because `mise run deny` then still passes. The approved table drops the old test (row 11) and tasks.md leaves the scenario to review, with no proof task. The operator must accept that, or a test must read these settings. |
| R-14 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A pull request runs the Rust check on macOS only where the platform can matter"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'A pull request runs the Rust check on macOS only where the platform can matter' is PARTIAL: The code holds, and the tests of rust_systems.py prove the first six scenarios. The gap is the scenario "The job rust follows the decision about the systems". test_ci_skips_rust_by_the_decision_only checks the output macos of the job affected, but no test reads strategy.matrix.os of the job rust. If that expression gave Linux only for each answer, every test would still pass. Either the operator accepts review alone, or that test also compares the matrix expression. |
| R-15 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Git hooks call the tasks"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'Git hooks call the tasks' is PARTIAL: The code holds: hk.pkl has each step, hook and glob of the three scenarios. The gap is the test. test_config.py reads only the hk pins and skippedPaths of hk.pkl, and `mise run hooks:check` still passes if a step such as config is removed. The approved table drops the old test (row 12), and there is no proof task. The operator must accept review alone, or a test must read the steps. |
| R-16 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The main branch requires one check"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'The main branch requires one check' is PARTIAL: The code holds, and test_ci_ok_covers_every_job proves the two scenarios about the aggregate check. The gap is "The ruleset names the aggregate check". test_the_script_asks_for_the_required_check ties the ruleset to the constant ci-ok, but no test reads the `name` of the job ci-ok, which is what GitHub reports. With `name: all-ok` in ci.yml, every test still passes. One assertion that compares that name with the ruleset closes it, or the operator accepts review alone (row 19 of the table). |
| R-17 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"CI runs the live tests for the changes that can break them"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'CI runs the live tests for the changes that can break them' is PARTIAL: The code holds in full; only test proof is missing. No test at head fails if games.yml loses its schedule, its start by hand or a named path, runs on another system, or runs another task. No proof task covers these steps, so no row can be post-merge. The gap is a recorded choice and no oversight: the owner approved the drop of these tests (table.md rows 34, 35 and 37, D1), and task 2.1 names review alone. The grade follows the rule that a scenario with no failing test is PARTIAL at most. The operator must decide: accept review alone for these scenarios, or ask for tests of the runner, the run step, the schedule and the start by hand. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A change of a release file starts a dry run"] | accepted | ticket: none; reason: The owner accepted review alone for these scenarios on 2026-12-30. The approved table.md drops their tests, and design.md lists them under Not covered. |  | operator override |  | the requirement 'A change of a release file starts a dry run' is PARTIAL: The code holds in full. Only a test is missing: in the scenario "The files that start a dry run", no test fails when the tag filter `v*` changes, or when a path such as `mise.toml` leaves the list. The test proves only that the list is not empty and that each listed path exists. Tasks 2.2 and row 71 of table.md leave the rest to review on purpose, with the approval of the owner. The operator can accept that, or ask for a test of the tag and of the content of the list. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .coderabbit/instructions/no-rust-for-text.md | f6b2a438fd71b3f665ac28a98b7f251545fe89b9 | sha256:b6ad5e26d4376a47f524a19c208a622d1d44c0e45cbefaa8d015bc9bed284cae |
| .coderabbit/instructions/no-test-of-text.md | 65052bc71966b2aaad93623256498b13dd11cf27 | sha256:0110cce218ca7bdefb0cc7b4540c957355933baf043467dbdf07607a5c0ad63b |
| .github/workflows/ci.yml | 404ab2e11ecb27840c60ab7bbbd9886b2133306c | sha256:ffe796d5f14feb365ae2de50dec3c86fbdff04d39807b8bbd5c3d4d5025c7f55 |
| Cargo.lock | 70c9388e6af92571f050a9fa8254c03a3a2c7cb4 | sha256:da9c7d6a3d196bf4645afece5b6c26bb8a8626e5549b82f7c84fa73c87231350 |
| Cargo.toml | 0a604ce0f9ef555e4d33acadf738cd0b22d031fb | sha256:a5219efc69c13917f4e0c8b38a71d0f7bcb507ebaf19a1d18d0673d7922cf618 |
| crates/mu-cli/Cargo.toml | 5a151a81b91c66f031eeb79fec07c32dfcb3c646 | sha256:2ace0d5f5c8fd1cc32a662714869a6b8fbcbd4f815cd280aba483da6533a8b6b |
| crates/mu-cli/tests/changelog.rs | absent | sha256:031cf2549007977bca40457893f94f227498294ed8a489c2d01160c281a5e402 |
| crates/mu-cli/tests/client_task.rs | absent | sha256:202a9b69db1aa9facc88b793cdcf0a3f555a0287d1470aacd3d5ec0407d5c4ac |
| crates/mu-cli/tests/release_tasks.rs | absent | sha256:181684608d9fefd877d9387687d6a8065c066c48ac741965e77fda79fdf0b5ff |
| crates/mu-cli/tests/repo_config.rs | absent | sha256:6741747b9f42a2050668946cdd165c80a025d88b107308c5ba1491d0df65ea18 |
| crates/mu-cli/tests/support/mod.rs | 9ae976634e712362cd2cec0e67fa45dba3c3c117 | sha256:f89102067adf417a0c49d91b47dc55adfd79efd6a7ff27b0ca38493b254ce92f |
| crates/mu-cli/tests/workspace_boundary.rs | 9cc142e7bd0c13879a870e0adcb05dc5f0e60375 | sha256:701430ee2f0bb21e099be40c59ed73e1bc534b9577ac9ca89c5b19ee9bccfd50 |
| deny.toml | bcff70d5b457bee2d195674e4b27b098ac706875 | sha256:9da641b8fab3bc1851d79a27ddcb11869989f2214d9fd448e1bc037980547f78 |
| dist-workspace.toml | 16450bb72eb6a33be639eeb3a0ef72c3cfec1c28 | sha256:bf69e7c8a6d4ec09755b51a5556d72bd15f097d9abbcccbb77b632d4064c8bb4 |
| docs/src/content/docs/contributing/build.md | 182cb98f0f5bd91d2ec74bd7c5e011f528472dd5 | sha256:d168d1d72d8ccc6995541d8b34e073b044a4218ee6cabf04a4aba9834b9762b5 |
| docs/src/content/docs/contributing/changelog.md | af3209e116cf6930f8fab14c9df52214a7accda2 | sha256:668009d8fdb4d33055ddf3bae9beefd7eec7056b49888504f77d8d253b2176bd |
| docs/src/content/docs/contributing/review.md | 5c08adf7daff30780b8ac4e0b590dc572786800c | sha256:91fe71efb817cbeed7d8b45bbeff106354be0db3fa08f9ce337614981299e609 |
| docs/src/content/docs/contributing/scripts.md | 730f8a9aba9d69c1daae44b46145f54a9e390874 | sha256:5e79070f21b2f02e5149555a105abc924d194b987d08d883578067a6f1932846 |
| docs/src/content/docs/decisions/client-layers.md | 416954f2bf183a071158e969b7e0cbe72acbce69 | sha256:a98072cc3e66a72de915d170764645883db1827289623078a8c3fa9ec0b73cc1 |
| docs/src/content/docs/decisions/input-editor.md | 413fbeb298014a2006593a7e16006a45f1136de4 | sha256:5ac8ae5574a2f2aa5711635966ce72b0b2a1a9d39fb8fa3eff1d193315588fa0 |
| docs/src/content/docs/decisions/terminal-client-architecture.md | 3156df42add94758113e57d4dcc7d10cd21d9850 | sha256:c9af5909a74f9cdf2bb34faae60b2ee5672b04a7e3693b6e2adbbeab4749442f |
| hk.pkl | bc5be262179fb8e44d33f12588f181456b711f79 | sha256:135d6b28a98c9443eb26abbd187809171f05c592088cd1ba415efa1346051390 |
| mise.toml | 2f1edd97d79cb31214bd03e73bfeab7b850f5be1 | sha256:23bacc451b6c7eff4100d96ed7a8a8aeac56ec4909f417ff789aceb786ed85c6 |
| openspec/changes/config-tests-to-pytest/.openspec.yaml | d8de5dd7b11a83dec6a24eeb83441363b94e44ca |  |
| openspec/changes/config-tests-to-pytest/clarify.md | d93173073d4b00b3aac64cb50710eaace43959ec |  |
| openspec/changes/config-tests-to-pytest/design.md | 633a35175f3ef5da09d08e7c7e49d31f845d3d46 |  |
| openspec/changes/config-tests-to-pytest/explore.md | 6fb487f0761b0aeae0daae2e9cce76357f2a5ab7 |  |
| openspec/changes/config-tests-to-pytest/proposal.md | 1c081d4ca198cceb8066c73419996fb53ad892ed |  |
| openspec/changes/config-tests-to-pytest/specs/client-connection/spec.md | 5f225dd69589c4381460efdaf709eb4e5226678e |  |
| openspec/changes/config-tests-to-pytest/specs/developer-workflow/spec.md | decb2a1e2ccf8840242d4826849257f308e521d2 |  |
| openspec/changes/config-tests-to-pytest/specs/live-games/spec.md | 68dcce2de6d8aba29cd60f5d7ff75d6e107bebcb |  |
| openspec/changes/config-tests-to-pytest/specs/release/spec.md | f27aa1bb64dd0295ebacc0ba2023980c6e52403c |  |
| openspec/changes/config-tests-to-pytest/table.md | d4e1f0f41dd3c9996920b8c3e4e5a9b8400c0c39 |  |
| openspec/changes/config-tests-to-pytest/tasks.md | sha256:e49fd6afd44362e24328d8b0b60bc4e8c6c2e8d8fab3a2caf4e384dce83cdeb3 |  |
| openspec/config.yaml | 01ec72927733ceb95a0c8cb853808b78aa363be0 | sha256:f9e5c5a34c01ccc1502837c3de768b04ba222411f78365bf03867841baee2b79 |
| openspec/review.json | absent |  |
| packaging/licenses/about.toml | 9023af93f36538ceb712e23dc4fcfc29cb87a907 | sha256:32750a39518238599229f1432f378d35aa0e60501c01920a545f68e986bf7894 |
| renovate.json | 2b1bc13d69acc50063a02888e3fcfa0074b08837 | sha256:cfcd7c23eec974d295079b6933efa7a263a6fa556ea6df4f5f9602364b84686b |
| scripts/conftest.py | 20104379198312136483eebebc5d299b46423586 | sha256:9abafb4fbd6904da22e850e69e86e2d05f22a64d0c5a8084ff3c265968f0e700 |
| scripts/merged_base.py | 7e24567e9502b7c2f731a2b570e7c4ea0df27a62 | sha256:3f6b1cf69d7105b472f9903231f8aa2fea866f03c6bde71878a5d2b60ca01373 |
| scripts/rust_check.py | 1d226d6b2aa95a73c86e6808fca35603eb6b7986 | sha256:eeaf1b80ea6da99556db8c375752ba92adca476e1e14722d71aea0a1cf4a2aec |
| scripts/rust_systems.py | 330e075fc3d93a20772e849d2388bac351d3eebc | sha256:96abd2b9eac14ba9ea394e4401790f7b4b1f329637b7193f3c83ad172ae1d026 |
| scripts/test_change_notes.py | 802ae7aa2635804ad76326b51643844287c89a81 | sha256:3704b38cb784749701f9bdfc5649a7570f8e39409513ce40dc683c8c57af3497 |
| scripts/test_client_task.py | 0467bd118d4e4c937a3456142c252691a1ab3f7a | sha256:ed2f02c77a1696a3d6a73d739562b8bbd3c2fa7658e43c640d160dd59a185fc9 |
| scripts/test_config.py | 9dad5e0d3414fc74397aa66691cd97070351b085 | sha256:272d897afad32d466282d2c8bbcb2de72aa7b20ab31855b322d68dba83db0bc6 |
| scripts/test_homebrew_cask.py | 086c7121dc262557b0eae9e1352e2b155a198392 | sha256:6b14088903ce4201e8cac7af5928ea08a44e3941c0393f86e8bf1f80b8968e99 |
| scripts/test_release_config.py | 17856d9f9696352e160fa66c6e7f51317a7f7d59 | sha256:be80deca0f557e659fba6eb3558faa2a4746b5d82bf3777ba35d0e6afdb1cda9 |
| scripts/test_release_gate.py | 186dc6c5e40317035ed3ae0fa99d9d2f7f7554f9 | sha256:9d33f28f1241886212421c23f901ba6beac556331cf26e644b0bf820a4a7a4ab |
| scripts/test_release_licenses.py | 3d4c96458e57c04f4ca471b23c4cef6ae98362b9 | sha256:4514c94ff831882172d668f0c471c4289c15005e12584ee6ce4b65154abd5fa0 |
| scripts/test_release_prove.py | 32e899dde7af71eebce4a3da1d98344c986c83ae | sha256:e7d9f975b3d4965ea2a82927c6d3853b86a68a20cb6f1589104ea853e88e4903 |
| scripts/test_release_sign.py | f84e9a8efc53601cda6b4ce9b06be686187e9d8d | sha256:ef8e88bcaeea180db06ddcae3800515953e81a9d13c022bcfb899810193900ed |
| scripts/test_release_tap.py | 446fa809cadfda9b625a62b807a8149ebd07ac0b | sha256:c7994cd13f805928abefa19298fb19f0401da01e3537d28a2bed85676e07b11c |
| scripts/test_release_verify.py | 7b5e0af2817c5fa8d4ec6d7076477017bbe3618b | sha256:08bae4ac306cb1c7de54796faa0b2fc0c85b97e99194490a909a62d4126c0058 |
| scripts/test_rust_check.py | bb00ceb7cc925894b422bb554d6e095b1d8b4f47 | sha256:f65a1221b02dc3cbb385a6446e2d5caed710cd00fc1b5e3007be3fe106248a35 |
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
