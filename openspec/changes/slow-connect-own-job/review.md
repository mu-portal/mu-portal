---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-31T16:16:34+00:00
head: 4d0d73679ea367c26f2666e31e0d849c63a2809b
round: 5
next_id: 11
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
| R-10 | verify | blocker | in-change | the requirement 'One task builds mu for use' is PARTIAL: The code holds, and each scenario has a test that asserts its THEN. Only 'CI runs the build task', the scenario that this change edits, has a passed run on record. The tests of the other six scenarios are in crates/mu-cli/tests/build_task.rs, and no line of verification-runs.txt runs that file: the runs are pytest, the lints and the docs. To reach MET, record a passed run of `cargo nextest run -p mu-cli --test build_task --locked` at this head. No code change is needed. | review > requirement — "One task builds mu for use" | change the code or the test so that the requirement is met, or change the delta spec | new-evidence |  | unmet-requirement |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-9 | verify | blocker | the requirement 'CI runs the tasks' is PARTIAL: The code holds in full; the tests do not cover each scenario. 'No tool release in the workflow' has no test. 'Workflow steps' has a test for the job rust only. In 'CI runs the tests with a slow connect', no test fails if the task test:slow-connect loses the feature or the delay of 100 ms goes away. This is the gap of R-9, which the operator accepted: the first two parts are older than this change, and design.md leaves the third to review alone. | review > requirement — "CI runs the tasks" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-9 | blocker | accepted | The owner accepted on 2026-12-31 that review alone covers the three scenario parts with no test. The owner approved in table.md of the change config-tests-to-pytest that the tests of the scenarios Workflow steps and No tool release in the workflow go away, and the text of the task test:slow-connect and its delay had no test before this change. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | c4bcd4795ce4819171200b7f2a381683280981de | 85575b747694cff5e996c024ebdaa1fa6f9f4526c8ecbbd65f728c8a7fd1cde4 | 98b3e55364cf | changes-requested | 7 | 0 | 0 | 0 |  |
| 2 | plan | check | 3f87e208ea61285133b8031e5e616ab3d3d2496d | 9edf0457a1b1f146f217e39ef1c8e6ee6dae2505b148faa997c128e0bf4fdba3 | 00d26c287203 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | f8180d47c3392617a2ac912457ad91fc31a181d3 | b06899fb6055b6859bb418d1a95739951243586ab011bf996cb2429da43cab7f | 00d26c287203 | changes-requested | 3 | 0 | 0 | 7 |  |
| 4 | implementation | retry | 010b219f7c9ea7fb8747945f037deeedbbde715e | b06899fb6055b6859bb418d1a95739951243586ab011bf996cb2429da43cab7f | 00d26c287203 | approve-with-notes | 0 | 1 | 0 | 2 |  |
| 5 | implementation | pass | 4d0d73679ea367c26f2666e31e0d849c63a2809b | 7da28b330bfbedb96cb84e4382970b65d37f28ccfa2104de375c9b7c89757f9a | 00d26c287203 | changes-requested | 0 | 1 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI runs the tasks | PARTIAL | .github/workflows/ci.yml:138 — "slow: [false]"; .github/workflows/ci.yml:211 — "save-if: ${{ !matrix.slow }}"; .github/workflows/ci.yml:219 — "run: mise run test:slow-connect"; crates/mu-server/src/slow_connect.rs:25 — "tokio::time::sleep(DELAY).await;"; scripts/test_config.py:112 — "assert entry == {"os": "ubuntu-latest", "slow": True}"; scripts/test_ci_cache.py:100 — "assert rust["with"]["save-if"] == "${{ !matrix.slow }}"" | The code holds in full; the tests do not cover each scenario. 'No tool release in the workflow' has no test. 'Workflow steps' has a test for the job rust only. In 'CI runs the tests with a slow connect', no test fails if the task test:slow-connect loses the feature or the delay of 100 ms goes away. This is the gap of R-9, which the operator accepted: the first two parts are older than this change, and design.md leaves the third to review alone. | 5 |
| One task builds mu for use | PARTIAL | mise.toml:47 — "cargo build -p mu-cli --locked --target-dir "${CARGO_TARGET_DIR:-target}""; .github/workflows/ci.yml:217 — "run: mise run build"; scripts/test_config.py:121 — "assert [runs[run]["if"] for run in system] == ["${{ !matrix.slow }}"] * 2"; crates/mu-cli/tests/build_task.rs:103 — "assert_eq!(workspace.placed(), "new signed");" | The code holds, and each scenario has a test that asserts its THEN. Only 'CI runs the build task', the scenario that this change edits, has a passed run on record. The tests of the other six scenarios are in crates/mu-cli/tests/build_task.rs, and no line of verification-runs.txt runs that file: the runs are pytest, the lints and the docs. To reach MET, record a passed run of `cargo nextest run -p mu-cli --test build_task --locked` at this head. No code change is needed. | 5 |
| An edit reuses a passed Rust result | MET | scripts/earlier_rust.py:64 — "if run["name"].startswith("rust (") and not run["name"].startswith(UNSTARTED)"; .github/workflows/ci.yml:111 — "if: github.event.action == 'edited' && !github.event.changes.base"; .github/workflows/ci.yml:34 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; scripts/test_earlier_rust.py:103 — "pytest.param([PASSED], id="each system passed"),"; scripts/test_earlier_rust.py:287 — "assert written.read_text() == f"{output}\\n""; scripts/test_config.py:100 — "assert earlier["if"] == "github.event.action == 'edited' && !github.event.changes.base"" |  | 5 |
| A doubt runs the Rust check | MET | scripts/earlier_rust.py:69 — "if run["conclusion"] != "success":"; .github/workflows/ci.yml:37 — "macos: ${{ steps.systems.outputs.macos != 'false' \|\| steps.earlier.outputs.passed == 'false' }}"; scripts/test_earlier_rust.py:160 — "id="the slow connect failed","; scripts/test_earlier_rust.py:204 — "assert reason in str(refused.value)"; scripts/test_config.py:93 — ""macos": "${{ steps.systems.outputs.macos != 'false' "" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Workflow steps | [{"file":"scripts/test_config.py","test":"test_the_slow_connect_run_is_a_job_of_its_own"}] | partial | pass | 5 |
| No tool release in the workflow |  | missing | not-run | 5 |
| CI runs the tests with a slow connect | [{"file":"scripts/test_config.py","test":"test_the_slow_connect_run_is_a_job_of_its_own"}] | partial | pass | 5 |
| One entry saves the Rust cache of GitHub | [{"file":"scripts/test_ci_cache.py","test":"test_only_an_entry_of_a_system_saves_the_rust_cache_of_github"},{"file":"scripts/test_ci_cache.py","test":"test_a_job_with_a_volume_uses_the_volume_and_no_cache_of_github"}] | covered | pass | 5 |
| The build task builds and places the binary | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_builds_signs_and_places_mu"},{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_places_the_mu_that_cargo_built"}] | covered | pass | 5 |
| A failed step keeps the older file | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_keeps_the_older_mu_after_a_failure"}] | covered | pass | 5 |
| CI runs the build task | [{"file":"scripts/test_config.py","test":"test_the_slow_connect_run_is_a_job_of_its_own"},{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"},{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"}] | covered | pass | 5 |
| An unchanged build stays in place | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_leaves_an_unchanged_build"}] | covered | pass | 5 |
| A change places a new build | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_places_a_changed_build"}] | covered | pass | 5 |
| A checksum that fails stops the task | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_stops_on_a_failed_checksum"}] | covered | pass | 5 |
| A failed write of the stamp | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_warns_on_a_failed_stamp"}] | covered | pass | 5 |
| Each system passed | [{"file":"scripts/test_earlier_rust.py","test":"test_a_passed_commit[each system passed]"},{"file":"scripts/test_earlier_rust.py","test":"test_the_output_of_the_script[a pass]"}] | covered | pass | 5 |
| Only Linux ran, and macOS is not needed | [{"file":"scripts/test_earlier_rust.py","test":"test_only_linux_ran_and_macos_is_not_needed"},{"file":"scripts/test_earlier_rust.py","test":"test_the_output_of_the_script[no need of macOS]"}] | covered | pass | 5 |
| A later run skipped the job | [{"file":"scripts/test_earlier_rust.py","test":"test_a_passed_commit[a later run skipped the job]"},{"file":"scripts/test_earlier_rust.py","test":"test_a_passed_commit[a later run skipped the job under its earlier name]"}] | covered | pass | 5 |
| Only an edit asks for the earlier result | [{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"}] | covered | pass | 5 |
| One system failed | [{"file":"scripts/test_earlier_rust.py","test":"test_a_doubt[one system failed]"},{"file":"scripts/test_earlier_rust.py","test":"test_the_output_of_the_script[a failure]"}] | covered | pass | 5 |
| The run with a slow connect failed | [{"file":"scripts/test_earlier_rust.py","test":"test_a_doubt[the slow connect failed]"}] | covered | pass | 5 |
| macOS is needed and did not run | [{"file":"scripts/test_earlier_rust.py","test":"test_a_doubt[macOS is needed and did not run]"}] | covered | pass | 5 |
| A doubt runs both systems | [{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"},{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"}] | covered | pass | 5 |
| A failure in another run of the commit | [{"file":"scripts/test_earlier_rust.py","test":"test_a_doubt[a failure in another run]"}] | covered | pass | 5 |
| A newer run was cancelled before its decision | [{"file":"scripts/test_earlier_rust.py","test":"test_a_doubt[a newer run was cancelled before its decision]"}] | covered | pass | 5 |
| A newer run was cancelled while it waited | [{"file":"scripts/test_earlier_rust.py","test":"test_a_doubt[a newer run was cancelled while it waited]"}] | covered | pass | 5 |
| A person runs the run again | [{"file":"scripts/test_earlier_rust.py","test":"test_the_output_of_the_script[a run again]"}] | covered | pass | 5 |
| No run decided yet | [{"file":"scripts/test_earlier_rust.py","test":"test_a_doubt[no run]"},{"file":"scripts/test_earlier_rust.py","test":"test_a_doubt[no run started the job]"}] | covered | pass | 5 |
| GitHub does not answer | [{"file":"scripts/test_earlier_rust.py","test":"test_the_output_of_the_script[GitHub does not answer]"},{"file":"scripts/test_earlier_rust.py","test":"test_an_incomplete_list[check runs]"}] | covered | pass | 5 |
| The run that asks does not count | [{"file":"scripts/test_earlier_rust.py","test":"test_a_passed_commit[each system passed]"},{"file":"scripts/test_earlier_rust.py","test":"test_the_output_of_the_script[a pass]"}] | covered | pass | 5 |

### Not run

- No tool release in the workflow: No test searches the workflows for a tool release. The gap is older than this change (R-9, accepted).

## Verification runs

- exit 0: `mise exec -- pytest scripts/test_config.py` (round 5)
- exit 0: `mise run test:scripts` (round 5)
- exit 0: `mise exec -- pytest scripts/test_ci_cache.py` (round 5)
- exit 0: `mise run lint:actions` (round 5)
- exit 0: `mise exec -- pytest scripts/test_earlier_rust.py` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py` (round 5)
- exit 0: `mise exec -- pytest scripts/test_config.py` (round 5)
- exit 0: `mise run test:scripts && mise run lint:actions && mise run lint:specs && mise run docs:check` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_builds_signs_and_places_mu)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_keeps_the_older_mu_after_a_failure)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_leaves_an_unchanged_build)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_a_changed_build)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_the_mu_that_cargo_built)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_stops_on_a_failed_checksum)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_warns_on_a_failed_stamp)'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_ci_cache.py::test_a_job_with_a_volume_uses_the_volume_and_no_cache_of_github'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_ci_cache.py::test_only_an_entry_of_a_system_saves_the_rust_cache_of_github'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_config.py::test_a_push_gets_the_decision_of_a_pull_request'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_config.py::test_ci_skips_rust_by_the_decision_only'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_config.py::test_the_slow_connect_run_is_a_job_of_its_own'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[a failure in another run]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[a newer run was cancelled before its decision]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[a newer run was cancelled while it waited]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[macOS is needed and did not run]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[no run started the job]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[no run]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[one system failed]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[the slow connect failed]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_passed_commit[a later run skipped the job under its earlier name]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_passed_commit[a later run skipped the job]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_passed_commit[each system passed]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_an_incomplete_list[check runs]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_only_linux_ran_and_macos_is_not_needed'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_the_output_of_the_script[a failure]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_the_output_of_the_script[a pass]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_the_output_of_the_script[a run again]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_the_output_of_the_script[GitHub does not answer]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_the_output_of_the_script[no need of macOS]'` (round 5)

## Dropped

None.

## Lens notes

- verify: The read check of task 3.1 holds: build.md states the job of its own on Linux, the edit rule, the runner of LINUX_RUNNER for both Linux jobs, and which job saves the Rust cache.
- verify: The grade PARTIAL of 'CI runs the tasks' is the same gap as R-9, which the operator accepted. There is no new evidence. The code holds.
- verify: The grade PARTIAL of 'One task builds mu for use' has one cause: verification-runs.txt of this round holds no run of crates/mu-cli/tests/build_task.rs. R-10 raised the same gap and is marked resolved, but no run on record in this round shows it. The change edits neither the task build nor that test file.
- verify: No file outside openspec/changes/ names ci:free-disk.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The step and the task `ci:free-disk` go away, because no entry makes two builds."] | resolved | resolved in round 3 from fixed 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  |  | No requirement and no read check carries the removal of the step and the task ci:free-disk. Only D2 and tasks 1.1 and 1.2 hold it. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"On a runner with no cache volume, only the entry of a system saves the Rust cache of GitHub."] | resolved | resolved in round 3 from fixed 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  |  | No requirement carries the rule that only the entry of a system saves the Rust cache of GitHub. D3 is in no row of the requirement map, and task 1.3 covers none. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The entry of the slow connect"],"the matrix of the job `rust` holds the key `slow` with the one value `false`"] | resolved | resolved in round 3 from fixed 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  |  | The planned matrix test does not test the type of `slow`. The `ci` fixture reads each value as text, so `slow: ["false"]` passes like `slow: [false]`. In GitHub the text is truthy, so no entry would run check or build. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scripts"],"Each other scenario of the two requirements keeps its test, and the change does not edit it."] | resolved | resolved in round 3 from fixed 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  |  | Task 2.1 says that each other scenario of the two requirements keeps its test. The scenario "Only an edit asks for the earlier result" has none: no test reads the `if` of the step `earlier`. The gap is older than this change. |
| R-5 | 1 | 3 | suggestion | deviates-design |  | ["artifact",["specs/developer-workflow/spec.md","Scenario: CI runs the build task"],"neither the step nor the job has `continue-on-error`"] | resolved | resolved in round 3 from fixed 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  | scope? in-change 0.62 | Task 1.1 leaves the `continue-on-error` step of "CI runs the build task" to review alone, which the rules of the project permit. The new test already reads the same job and steps, so it can hold this step too. |
| R-6 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"A commit whose run with a slow connect did not pass gets no skip of the Rust check for an edit, and no release."] | resolved | resolved in round 3 from fixed 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  | severity? should-fix 0.67 | I2 says that a commit whose slow-connect run did not pass gets no skip and no release. A commit with both systems passed and no slow-connect check at all gets both. A commit checked under the old workflow has this form, and `## Not covered` does not list it. |
| R-7 | 1 | 3 | suggestion | in-change |  | ["artifact",["explore.md","Assumptions"],"The checks of the commits f2164f91, 7d7e0a43 and e210c26b of `main`: `rust (${{ matrix.os }})`, skipped"] | resolved | resolved in round 3 from fixed 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  | severity? should-fix 0.75 | The test of I3 compares the script with the workflow, not with the name that GitHub shows. The exploration saw the raw name only for the old, simple expression. If GitHub shows the new one in another form, each skipped run ends later skips for that commit. No follow-up step reads the name. |
| R-8 | 3 | 4 | should-fix | in-change | false-test | ["path","scripts/test_config.py",115] | resolved | resolved in round 4 from fixed 010b219f7c9ea7fb8747945f037deeedbbde715e | 3 |  |  | The test puts the run steps of the job rust into a dict by their command, so a second step with the same command is lost. An earlier step `mise run test:slow-connect` with no `if` would run in each entry, and the test would still pass. |
| R-9 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"CI runs the tasks"] | accepted | ticket: none; reason: The owner accepted on 2026-12-31 that review alone covers the three scenario parts with no test. The owner approved in table.md of the change config-tests-to-pytest that the tests of the scenarios Workflow steps and No tool release in the workflow go away, and the text of the task test:slow-connect and its delay had no test before this change. |  | operator override |  | the requirement 'CI runs the tasks' is PARTIAL: The code holds in full; the tests do not cover each scenario. 'No tool release in the workflow' has no test. 'Workflow steps' has one for the job rust only. In 'CI runs the tests with a slow connect', no test fails if the task test:slow-connect loses the feature or the delay of 100 ms goes away. The first two gaps are older than this change: config-tests-to-pytest dropped their tests on purpose, and design.md leaves the third to review alone. To reach MET, add these tests in scripts/test_config.py and one for the delay, or let the operator accept the gaps. |
| R-10 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One task builds mu for use"] |  | reopened from resolved: resolved in round 4 from fixed 010b219f7c9ea7fb8747945f037deeedbbde715e | 3 |  |  | the requirement 'One task builds mu for use' is PARTIAL: The code holds, and each scenario has a test that asserts its THEN. But no run in verification-runs.txt runs crates/mu-cli/tests/build_task.rs, which holds the tests of six of the seven scenarios. The runs are of pytest, the lints and the docs only, so nothing on record shows that these tests pass at head. To reach MET, add the run `cargo nextest run -p mu-cli --test build_task --locked`. The change does not edit the task build or this test file. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .github/workflows/ci.yml | 4cb29fa26d07a5265784f8644b3fc4042559dcdc | sha256:65da4de2eeef53d35d6afe26441d911d41f437fb64ad1e32720d8fa397c41598 |
| docs/src/content/docs/contributing/build.md | 7651ee54af8d05bbc794c1ed478f1d3050ea08df | sha256:4f55c0b641b3236fd416539c2b9dee0b5c2dd5bc965ded3c7dc42cc97318df4f |
| mise.toml | eb28f0e44489c7f3e86f1ccf9f59a0a576d4286d | sha256:a0d6f014ad7ff4832de34f35752997abc92263b056c0fea0e6fb17253775941a |
| openspec/changes/slow-connect-own-job/.openspec.yaml | 042d379aa92029f2a755a257577fc00219f29287 |  |
| openspec/changes/slow-connect-own-job/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/slow-connect-own-job/design.md | ed287c8b87efd6bbc969352b1b50bcd20adfe104 |  |
| openspec/changes/slow-connect-own-job/explore.md | e6257b9c6e69a4535191083263978d63032a8e9e |  |
| openspec/changes/slow-connect-own-job/proposal.md | 36327bf2e9112705a2e39b2a43eb560d9fa9b8e2 |  |
| openspec/changes/slow-connect-own-job/specs/developer-workflow/spec.md | 0f3ad9632cba3b60322e93d18e2865768689d4a2 |  |
| openspec/changes/slow-connect-own-job/tasks.md | sha256:307584e7ec944ea7d742fdb14d63cee06ddaa5169df03d9effad8a3c39191876 |  |
| openspec/review.json | absent |  |
| scripts/earlier_rust.py | 4f25650368713bffaf515022ea3b6c115fe827e5 | sha256:d7012f1a107706ea71711f744ceee6626047a7d3a5168c4078239862a6591592 |
| scripts/test_ci_cache.py | f711f8ebb509fa5e2b894131fb7ef96a0afd27be | sha256:2b6d7cf5474709ade650a449b59df08dca8a17ce78be4ce75a689fecaf46d407 |
| scripts/test_config.py | 70dbc0c96c7466205cc925d8a98ef6edd089c79a | sha256:a93e49faf64f93c806b8868e562f86b9c7028e13a2a989f481e6146c0d70c214 |
| scripts/test_earlier_rust.py | 24655223bf8ca8beb32d388dcb607a9b1049f871 | sha256:049491349dc9630d70534503da6cea9cb9c0d3dd0d7c5ea7f39e452f87153b42 |
| scripts/test_rust_check.py | 61de49beb6bdcd4083428cb43bdf3b280f68e7db | sha256:db07c25f0ea085da95acf256bbba04d39cb28a24dc7aa5168f5b56109bfed443 |

## Plan review (2026-12-31)

Verdict approve at head 3f87e208ea61285133b8031e5e616ab3d3d2496d.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
