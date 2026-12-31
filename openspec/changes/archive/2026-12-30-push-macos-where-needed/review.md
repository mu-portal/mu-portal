---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-30T23:41:12+00:00
head: 45f72a280a7c32837246f65d68c11c2a3e290428
round: 5
next_id: 7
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
| R-6 | verify | blocker | in-change | the requirement 'One task builds mu for use' is PARTIAL: The code holds the whole requirement, and six of its seven scenarios have a test. Only 'CI runs the build task' has none: no test fails if the step `mise run build` of ci.yml goes away or gets an `if` or `continue-on-error`. design.md, Not covered, leaves it to review alone, and row 10 of the approved table.md dropped its test. The code needs no fix. Either the owner accepts review alone for this scenario in this change, or scripts/test_config.py asserts the step and the absent keys. | review > requirement — "One task builds mu for use" | change the code or the test so that the requirement is met, or change the delta spec | new-evidence |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-2 | should-fix | accepted | The owner accepted the gap. A check that refuses the released version beside a new note can fail the release commit itself. design.md states the gap under Not covered. |  |
| R-6 | blocker | accepted | The owner accepted on 2026-12-30 that review alone covers the scenario CI runs the build task. Row 10 of table.md of config-tests-to-pytest drops its test, and design.md lists it under Not covered. The failed copy has a test. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | a06f90ec49f058fd3320c0e17da73f44b1c063d5 | d9170eeb26bbaf8af9d1012dc6bf19df1421cac2dea68e3f336657a04c2ff40b | 3e448215664f | changes-requested | 5 | 0 | 0 | 0 |  |
| 2 | plan | check | 15a5a189e32b21e3889c5c825f227020faf41301 | d38fec458ca9591bb6ffb35d3d6fd7155e08b0c4e33f4e8643bbce09b924c2f7 | 62548eb3d037 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 5cac37088bc17ddf2f4ea10d5a1de9f6bc6677bc | 1eede3fc70b9615eba3740a55bbe5d23a354f1cd7d362a35c67a148b2a4006eb | 62548eb3d037 | changes-requested | 1 | 0 | 0 | 4 |  |
| 4 | implementation | retry | 8b73a928bd24b2845fa422a7a6e0ac97fd0cac07 | 02e01b978fde9b1d41f3c689eb26c1a4bd954c16763c631a236e73d33d46235d | 62548eb3d037 | approve | 0 | 0 | 0 | 1 |  |
| 5 | implementation | pass | 45f72a280a7c32837246f65d68c11c2a3e290428 | ea81f6aafbdcf66b20d4165c880758a2399fe31c820f189dc5fe860bb9d3512c | 62548eb3d037 | changes-requested | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The Rust check runs on macOS only where the platform can matter | MET | .github/workflows/ci.yml:102 — "BASE_COMMIT: ${{ github.event_name == 'push' && github.event.before \|\| steps.merge.outputs.base }}"; .github/workflows/ci.yml:136 — "${{ fromJSON(needs.affected.outputs.macos == 'false'"; scripts/rust_systems.py:97 — "conditions = files_with_condition("HEAD") \| files_with_condition(base)"; scripts/test_config.py:111 — ""BASE_COMMIT": "${{ github.event_name == 'push' && github.event.before ""; scripts/test_rust_systems.py:164 — "assert output == "macos=true\\n"" |  | 5 |
| A pull request can ask for the macOS check | MET | scripts/rust_systems.py:88 — "if REQUEST.search(body):"; .github/workflows/ci.yml:104 — "PR_BODY: ${{ github.event.pull_request.body }}"; scripts/test_rust_systems.py:185 — "assert "description" in reason"; scripts/test_rust_systems.py:199 — "assert ask({RUST: PLAIN}, body=body)[0] == "macos=false\\n""; scripts/test_config.py:114 — ""PR_BODY": "${{ github.event.pull_request.body }}"," |  | 5 |
| One task builds mu for use | PARTIAL | mise.toml:90 — "mv -f "$new/mu" target/local/mu"; .github/workflows/ci.yml:203 — "- run: mise run build"; crates/mu-cli/tests/build_task.rs:151 — "("cp", "exit 1"),"; design.md > Not covered — "The scenario "CI runs the build task" of the requirement "One task builds mu for use". Review alone covers it." | The code holds the whole requirement, and six of its seven scenarios have a test. Only 'CI runs the build task' has none: no test fails if the step `mise run build` of ci.yml goes away or gets an `if` or `continue-on-error`. design.md, Not covered, leaves it to review alone, and row 10 of the approved table.md dropped its test. The code needs no fix. Either the owner accepts review alone for this scenario in this change, or scripts/test_config.py asserts the step and the absent keys. | 5 |
| The version between two releases is a development version | MET | Cargo.toml:7 — "version = "0.2.0-dev""; mise.toml:183 — "allowed="$allowed $(changie next "$part" --prerelease dev)""; mise.toml:186 — "*" v$version "*) ;;"; .changie.yaml:36 — "replace: '${1}"{{.VersionNoPrefix}}"'"; scripts/test_change_notes.py:127 — "assert answer.returncode == 0, answer"; scripts/test_change_notes.py:130 — "assert f"Cargo.toml: the version {version} is" in answer.stderr" |  | 5 |
| A release commit gets the Rust check on both systems | MET | scripts/rust_systems.py:61 — "if not name.startswith(KNOWN_FOLDERS):"; scripts/rust_systems.py:93 — "return f"{name!r} can change the build""; .github/workflows/ci.yml:102 — "BASE_COMMIT: ${{ github.event_name == 'push' && github.event.before \|\| steps.merge.outputs.base }}"; .github/workflows/ci.yml:137 — "&& '["ubuntu-latest"]' \|\| '["ubuntu-latest", "macos-latest"]') }}"; scripts/test_rust_systems.py:150 — ""Cargo.toml","; scripts/test_rust_systems.py:165 — "assert path in reason"; scripts/test_config.py:109 — "assert "if" not in systems" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Rust files with no platform condition | [{"file":"scripts/test_rust_systems.py","test":"test_a_file_that_cannot_differ_needs_no_macos"},{"file":"scripts/test_rust_systems.py","test":"test_a_near_miss_needs_no_macos"}] | covered | pass | 5 |
| A Rust file with a platform condition | [{"file":"scripts/test_rust_systems.py","test":"test_a_platform_condition_needs_macos"}] | covered | pass | 5 |
| A platform condition that the pull request removes | [{"file":"scripts/test_rust_systems.py","test":"test_a_removed_condition_needs_macos"}] | covered | pass | 5 |
| A build file | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"}] | covered | pass | 5 |
| A file outside the known folders | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"}] | covered | pass | 5 |
| An uncertain answer | [{"file":"scripts/test_rust_systems.py","test":"test_a_doubt_needs_macos"},{"file":"scripts/test_rust_systems.py","test":"test_a_file_that_git_cannot_read_is_a_doubt"}] | covered | pass | 5 |
| The job rust follows the decision about the systems | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"}] | covered | pass | 5 |
| A push of only files with no platform difference | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"},{"file":"scripts/test_config.py","test":"test_ci_ok_covers_every_job"},{"file":"scripts/test_rust_systems.py","test":"test_a_file_that_cannot_differ_needs_no_macos"}] | covered | pass | 5 |
| A push of several commits | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"}] | covered | pass | 5 |
| The line is there | [{"file":"scripts/test_rust_systems.py","test":"test_the_line_asks_for_macos"}] | covered | pass | 5 |
| The words inside another line | [{"file":"scripts/test_rust_systems.py","test":"test_another_description_asks_for_nothing"}] | covered | pass | 5 |
| The push of a merge does not read the line | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_rust_systems.py","test":"test_another_description_asks_for_nothing"}] | covered | pass | 5 |
| The build task builds and places the binary | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_builds_signs_and_places_mu"},{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_places_the_mu_that_cargo_built"}] | covered | pass | 5 |
| A failed step keeps the older file | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_keeps_the_older_mu_after_a_failure"}] | covered | pass | 5 |
| CI runs the build task |  | missing | not-run | 5 |
| An unchanged build stays in place | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_leaves_an_unchanged_build"}] | covered | pass | 5 |
| A change places a new build | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_places_a_changed_build"}] | covered | pass | 5 |
| A checksum that fails stops the task | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_stops_on_a_failed_checksum"}] | covered | pass | 5 |
| A failed write of the stamp | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_warns_on_a_failed_stamp"}] | covered | pass | 5 |
| A development version passes | [{"file":"scripts/test_change_notes.py","test":"test_the_version_is_a_release_or_a_development_version"}] | covered | pass | 5 |
| A release commit passes | [{"file":"scripts/test_change_notes.py","test":"test_the_version_is_a_release_or_a_development_version"}] | covered | pass | 5 |
| A version that is not released and has no mark | [{"file":"scripts/test_change_notes.py","test":"test_the_version_is_a_release_or_a_development_version"}] | covered | pass | 5 |
| A development version that is too old | [{"file":"scripts/test_change_notes.py","test":"test_the_version_is_a_release_or_a_development_version"}] | covered | pass | 5 |
| A development version that skips a step | [{"file":"scripts/test_change_notes.py","test":"test_the_version_is_a_release_or_a_development_version"}] | covered | pass | 5 |
| The commit of a release | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"},{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"},{"file":"scripts/test_config.py","test":"test_one_path_list_decides_the_skip"}] | covered | pass | 5 |

### Not run

- CI runs the build task: No test reads the step `mise run build`. design.md, Not covered, leaves the scenario to review alone. A read of ci.yml at head shows that it holds.

## Verification runs

- exit 0: `mise run test:config` (round 5)
- exit 0: `mise run test:scripts` (round 5)
- exit 0: `mise run lint:actions` (round 5)
- exit 0: `mise run lint:changes` (round 5)
- exit 0: `mise exec -- dist plan` (round 5)
- exit 0: `mise run check && mise run docs:check` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_builds_signs_and_places_mu)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_keeps_the_older_mu_after_a_failure)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_leaves_an_unchanged_build)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_a_changed_build)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_the_mu_that_cargo_built)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_stops_on_a_failed_checksum)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_warns_on_a_failed_stamp)'` (round 5)
- exit 0: `mise exec -- pytest scripts/test_change_notes.py::test_the_version_is_a_release_or_a_development_version` (round 5)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_a_push_gets_the_decision_of_a_pull_request` (round 5)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_ci_ok_covers_every_job` (round 5)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_ci_skips_rust_by_the_decision_only` (round 5)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_one_path_list_decides_the_skip` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_build_file_needs_macos` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_doubt_needs_macos` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_file_that_cannot_differ_needs_no_macos` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_file_that_git_cannot_read_is_a_doubt` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_near_miss_needs_no_macos` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_platform_condition_needs_macos` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_removed_condition_needs_macos` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_another_description_asks_for_nothing` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_the_line_asks_for_macos` (round 5)

## Dropped

None.

## Lens notes

- verify: The PARTIAL grade of 'One task builds mu for use' has one cause: the scenario 'CI runs the build task' has no test. The other half of R-6, the failed copy, is fixed: build_task_keeps_the_older_mu_after_a_failure now has the case ("cp", "exit 1").
- verify: table.md of the archived change config-tests-to-pytest, row 10, does drop the test ci_runs_the_build_task, as design.md says. R-6 is recorded as resolved and not as accepted. The grading rule has no grade for a gap that the owner accepts, so the grade stays PARTIAL until the owner accepts it for this change or a test exists.
- verify: test_a_push_gets_the_decision_of_a_pull_request compares parsed keys and expressions of ci.yml. This review counts those expressions as code of the project, because GitHub runs them and a wrong edit of them fails the test. So it is no not-our-code finding.
- verify: The read checks of tasks 1.3 and 2.4 hold: build.md lines 283 to 298, and changelog.md lines 90 to 94 and 136 to 142.
- verify: The accepted row R-2 still describes the code: lint:changes accepts the released version after a release. Not covered of design.md lists it, so it lowers no grade.
- verify: Decisions D1 to D4 hold at head in ci.yml, Cargo.toml, mise.toml, hk.pkl and the page contributing/changelog.md. The read checks of tasks.md belong to batch 1 and are not judged here.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The change notes decide the number of a release, with `changie next auto`."] | resolved | resolved in round 3 from fixed a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | No requirement and no read check states that the change notes decide the number of a release. D4 leaves the rule to the changelog page, and the read check of task 2.4 also holds for a page that keeps the rule of the phases. |
| R-2 | 1 | 1 | should-fix | deviates-design | wrong-behaviour | ["artifact",["specs/release/spec.md","Requirement: The version between two releases is a development version"],"Between two releases, `Cargo.toml` SHALL hold a development version"] | accepted | ticket: none; reason: The owner accepted the gap. A check that refuses the released version beside a new note can fail the release commit itself. design.md states the gap under Not covered. |  |  | scope? in-change 0.70 | The requirement says that Cargo.toml holds a development version between two releases, but the check accepts the released version for all of that time. If the owner forgets the pull request after v0.2.0, every later commit passes with 0.2.0, and `mu version` of a build from main shows a released number. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Requirement: The version between two releases is a development version"],"nor the next patch, minor or major version after it with `-dev`, THEN the task `lint:changes` SHALL fail"] | resolved | resolved in round 3 from fixed a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | No case tests a development version one past the allowed steps. A task that accepts each later version with `-dev` passes all four scenarios, although the requirement refuses 0.3.0-dev or 0.1.2-dev after v0.1.0. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A push of several commits"],"it compares A with C, so the job `rust` runs on Linux and on macOS"] | resolved | resolved in round 3 from fixed a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | The scenario of a push of several commits needs the filter to compare A with C. Task 1.1 asserts only BASE_COMMIT, which the script uses for the platform conditions. The list of changed files comes from the filter, and no test holds its base empty for a push. If the filter compares only the last commit, mise.toml is missed and the test still passes. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A push of only files with no platform difference"],"the run has the job `rust (ubuntu-latest)` and no job `rust (macos-latest)`"] | resolved | resolved in round 3 from fixed a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | The THEN of a push with no platform difference is a run with rust (ubuntu-latest), no rust (macos-latest) and a green ci-ok. The named tests stop at the output of the job affected, and none reads the matrix. The only proof on a real run is a plain bullet under Workflow follow-up, which no task tracks. |
| R-6 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One task builds mu for use"] | accepted | ticket: none; reason: The owner accepted on 2026-12-30 that review alone covers the scenario CI runs the build task. Row 10 of table.md of config-tests-to-pytest drops its test, and design.md lists it under Not covered. The failed copy has a test. | 3 | operator override |  | the requirement 'One task builds mu for use' is PARTIAL: The code holds the whole requirement. Two scenarios lack a test. 'CI runs the build task': no test fails if the step `mise run build` goes away or gets an `if` or `continue-on-error`. Task 1.1 leaves it to review alone, but `## Not covered` of design.md does not list it. 'A failed step keeps the older file': no case makes the copy fail, because a cargo with no output already fails at the checksum. Fix: assert the step and the absent keys in scripts/test_config.py, and add the case ("cp", "exit 1") to build_task_keeps_the_older_mu_after_a_failure. Or the owner accepts review alone for them. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .github/workflows/ci.yml | 1d7ce2c381f43efdcdeab887aba465291e3d5683 | sha256:f1959c8242cc6f069e8d0918899c3763b9efc3135546262ed94cf965426a698b |
| Cargo.lock | 702d13570758a40c0ed3144d1f342661f091f39b | sha256:c68db529fe1ad3e5d16c851e6933a8c723280473e291d2b7577f9a08d9f32003 |
| Cargo.toml | af30384e5135b7a19c4317e1af9adbd10feb39a3 | sha256:ba9a566501e3addc1d2d7100aedc76134d6e33b1d25e54b5812276ae8af09918 |
| crates/mu-cli/tests/build_task.rs | c5a8e5455d4b8ac277cd10f58205323aeac59986 | sha256:6d3cf81f83a5c5d7d2b07920ec3e65a9a6e71bc2dececdbfed161855731f027e |
| docs/src/content/docs/contributing/build.md | 2f352b8211caeec3288fba94094973339f009188 | sha256:1d226fddd70611677611b751cfaa8d765e5eca8d9c533e1284292d4b7d101772 |
| docs/src/content/docs/contributing/changelog.md | 89292b1a25b48bb91d88d9609b067e67df3e86f8 | sha256:e055f757516f2b102d1a5ce123a62b9534760ca81e66857c93cf4004d2e42e97 |
| hk.pkl | a6ca0cd3ebf3495651c2543b752606480b796414 | sha256:9cd99240fdb77ffcdfa0f619d83740995a10cae376b241e07c58f72d1e121fb9 |
| mise.toml | 504d524488607853f7ec1cc4e5f79b6f13e5211f | sha256:f5ed071baa2d9f80ab8b3aadce8d7f5bdee3a6719a74405ec5f6737e7d6b4361 |
| openspec/changes/push-macos-where-needed/.openspec.yaml | bec667d4c9cc9386f902cd69655913794777d834 |  |
| openspec/changes/push-macos-where-needed/clarify.md | 700ac26c7a3f57e33bc03177d27d6d49fff866bd |  |
| openspec/changes/push-macos-where-needed/design.md | 076c6fb7b0876e084ec136b998892224e89c56ac |  |
| openspec/changes/push-macos-where-needed/explore.md | 2050981e504c98aefee0b73a5ff84176c57d20db |  |
| openspec/changes/push-macos-where-needed/proposal.md | 035418d33c6343fb194f764f00dcc46ea0db719a |  |
| openspec/changes/push-macos-where-needed/specs/developer-workflow/spec.md | fd7224d52fa262c472b13b08ad119256d0881bf3 |  |
| openspec/changes/push-macos-where-needed/specs/release/spec.md | 005b4f0d719e8f89075f8069f09a72500a0f91c0 |  |
| openspec/changes/push-macos-where-needed/tasks.md | sha256:dae5c80008798388014db44974309f3705c5ebdd4ceb6581983c81fab8fdf566 |  |
| openspec/review.json | absent |  |
| scripts/rust_check.py | 46d18ae310905a75e3695d0be23a12a999600fee | sha256:bd9ceccb1322230408915585ec127f19132d419d3bbd643afda7423d2006e15a |
| scripts/rust_systems.py | 293dc0bc5e511234b0fcee264d54e520a4a5357f | sha256:febe18b9934b8c229eee2ba33cdc2eeab78ac10913093f9fe1795f5a5c5d83f3 |
| scripts/test_change_notes.py | c70942ebd7a5596add506113bbf4f513de636406 | sha256:71b1498f064d2243ccfdd538f46019bd2b2c7cedf5917bebd0f09fe9d79ac4ce |
| scripts/test_config.py | 852e8226adc13bf4c201c3b0784aba199e2d08ec | sha256:06e85c112af36aa52b261fa2b00ae1e1af1c55dc78d846b22d3b2366ab8c2f23 |
| scripts/test_rust_systems.py | 134a7f2cd19154edec81aa410092e6cff4195093 | sha256:347a8677465aba32b6edcd1aa363c2a14cbf9afbedf0b91aa785cf54b614fb5b |
| spikes/Cargo.lock | c89e1504bd25cf7d6041a8a3b3e1ed0f1b6de9fc | sha256:48797f11fa946473510fad0b9bb71ccab773dcbac80b23d9e448ab97950e09b7 |

## Plan review (2026-12-30)

Verdict approve at head 15a5a189e32b21e3889c5c825f227020faf41301.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
