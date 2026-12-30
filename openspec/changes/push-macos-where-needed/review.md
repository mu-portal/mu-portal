---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-30T23:24:47+00:00
head: 5cac37088bc17ddf2f4ea10d5a1de9f6bc6677bc
round: 3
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
| R-6 | verify | blocker | in-change | the requirement 'One task builds mu for use' is PARTIAL: The code holds the whole requirement. Two scenarios lack a test. 'CI runs the build task': no test fails if the step `mise run build` goes away or gets an `if` or `continue-on-error`. Task 1.1 leaves it to review alone, but `## Not covered` of design.md does not list it. 'A failed step keeps the older file': no case makes the copy fail, because a cargo with no output already fails at the checksum. Fix: assert the step and the absent keys in scripts/test_config.py, and add the case ("cp", "exit 1") to build_task_keeps_the_older_mu_after_a_failure. Or the owner accepts review alone for them. | review > requirement — "One task builds mu for use" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-2 | should-fix | accepted | The owner accepted the gap. A check that refuses the released version beside a new note can fail the release commit itself. design.md states the gap under Not covered. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | a06f90ec49f058fd3320c0e17da73f44b1c063d5 | d9170eeb26bbaf8af9d1012dc6bf19df1421cac2dea68e3f336657a04c2ff40b | 3e448215664f | changes-requested | 5 | 0 | 0 | 0 |  |
| 2 | plan | check | 15a5a189e32b21e3889c5c825f227020faf41301 | d38fec458ca9591bb6ffb35d3d6fd7155e08b0c4e33f4e8643bbce09b924c2f7 | 62548eb3d037 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 5cac37088bc17ddf2f4ea10d5a1de9f6bc6677bc | 1eede3fc70b9615eba3740a55bbe5d23a354f1cd7d362a35c67a148b2a4006eb | 62548eb3d037 | changes-requested | 1 | 0 | 0 | 4 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The Rust check runs on macOS only where the platform can matter | MET | .github/workflows/ci.yml:102 — "BASE_COMMIT: ${{ github.event_name == 'push' && github.event.before \|\| steps.merge.outputs.base }}"; .github/workflows/ci.yml:136 — "${{ fromJSON(needs.affected.outputs.macos == 'false'"; scripts/rust_systems.py:97 — "conditions = files_with_condition("HEAD") \| files_with_condition(base)"; scripts/test_config.py:109 — "assert "if" not in systems"; scripts/test_config.py:122 — "assert rust["strategy"]["matrix"]["os"] == ("; scripts/test_rust_systems.py:79 — "assert ask({path: text})[0] == "macos=false\\n""; scripts/test_rust_systems.py:218 — "assert reason in printed" |  | 3 |
| A pull request can ask for the macOS check | MET | scripts/rust_systems.py:88 — "if REQUEST.search(body):"; .github/workflows/ci.yml:104 — "PR_BODY: ${{ github.event.pull_request.body }}"; scripts/test_rust_systems.py:185 — "assert "description" in reason"; scripts/test_rust_systems.py:199 — "assert ask({RUST: PLAIN}, body=body)[0] == "macos=false\\n""; scripts/test_config.py:114 — ""PR_BODY": "${{ github.event.pull_request.body }}"," |  | 3 |
| One task builds mu for use | PARTIAL | mise.toml:90 — "mv -f "$new/mu" target/local/mu"; .github/workflows/ci.yml:203 — "- run: mise run build"; crates/mu-cli/tests/build_task.rs:103 — "assert_eq!(workspace.placed(), "new signed");"; crates/mu-cli/tests/build_task.rs:150 — "("cargo", ":"),"; scripts/test_config.py:97 — "assert rust["if"] == "needs.affected.outputs.rust != 'false'"" | The code holds the whole requirement. Two scenarios lack a test. 'CI runs the build task': no test fails if the step `mise run build` goes away or gets an `if` or `continue-on-error`. Task 1.1 leaves it to review alone, but `## Not covered` of design.md does not list it. 'A failed step keeps the older file': no case makes the copy fail, because a cargo with no output already fails at the checksum. Fix: assert the step and the absent keys in scripts/test_config.py, and add the case ("cp", "exit 1") to build_task_keeps_the_older_mu_after_a_failure. Or the owner accepts review alone for them. | 3 |
| The version between two releases is a development version | MET | Cargo.toml:7 — "version = "0.2.0-dev""; mise.toml:183 — "allowed="$allowed $(changie next "$part" --prerelease dev)""; mise.toml:188 — "echo "Cargo.toml: the version $version is not the newest release or a development version after it."; .changie.yaml:36 — "replace: '${1}"{{.VersionNoPrefix}}"'"; scripts/test_change_notes.py:127 — "assert answer.returncode == 0, answer"; scripts/test_change_notes.py:130 — "assert f"Cargo.toml: the version {version} is" in answer.stderr" |  | 3 |
| A release commit gets the Rust check on both systems | MET | scripts/rust_systems.py:61 — "if not name.startswith(KNOWN_FOLDERS):"; scripts/rust_systems.py:93 — "return f"{name!r} can change the build""; .github/workflows/ci.yml:99 — "- run: mise run ci:rust-systems"; .github/workflows/ci.yml:137 — "&& '["ubuntu-latest"]' \|\| '["ubuntu-latest", "macos-latest"]') }}"; scripts/test_rust_systems.py:164 — "assert output == "macos=true\\n""; scripts/test_rust_systems.py:165 — "assert path in reason"; scripts/test_config.py:109 — "assert "if" not in systems" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Rust files with no platform condition | [{"file":"scripts/test_rust_systems.py","test":"test_a_file_that_cannot_differ_needs_no_macos"},{"file":"scripts/test_rust_systems.py","test":"test_a_near_miss_needs_no_macos"}] | covered | pass | 3 |
| A Rust file with a platform condition | [{"file":"scripts/test_rust_systems.py","test":"test_a_platform_condition_needs_macos"}] | covered | pass | 3 |
| A platform condition that the pull request removes | [{"file":"scripts/test_rust_systems.py","test":"test_a_removed_condition_needs_macos"}] | covered | pass | 3 |
| A build file | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"}] | covered | pass | 3 |
| A file outside the known folders | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"}] | covered | pass | 3 |
| An uncertain answer | [{"file":"scripts/test_rust_systems.py","test":"test_a_doubt_needs_macos"},{"file":"scripts/test_rust_systems.py","test":"test_a_file_that_git_cannot_read_is_a_doubt"}] | covered | pass | 3 |
| The job rust follows the decision about the systems | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"}] | covered | pass | 3 |
| A push of only files with no platform difference | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"},{"file":"scripts/test_config.py","test":"test_ci_ok_covers_every_job"},{"file":"scripts/test_rust_systems.py","test":"test_a_file_that_cannot_differ_needs_no_macos"}] | covered | pass | 3 |
| A push of several commits | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"}] | covered | pass | 3 |
| The line is there | [{"file":"scripts/test_rust_systems.py","test":"test_the_line_asks_for_macos"}] | covered | pass | 3 |
| The words inside another line | [{"file":"scripts/test_rust_systems.py","test":"test_another_description_asks_for_nothing"}] | covered | pass | 3 |
| The push of a merge does not read the line | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_rust_systems.py","test":"test_another_description_asks_for_nothing"}] | covered | pass | 3 |
| The build task builds and places the binary | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_builds_signs_and_places_mu"},{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_places_the_mu_that_cargo_built"}] | covered | pass | 3 |
| A failed step keeps the older file | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_keeps_the_older_mu_after_a_failure"}] | partial | pass | 3 |
| CI runs the build task | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"}] | partial | pass | 3 |
| An unchanged build stays in place | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_leaves_an_unchanged_build"}] | covered | pass | 3 |
| A change places a new build | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_places_a_changed_build"}] | covered | pass | 3 |
| A checksum that fails stops the task | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_stops_on_a_failed_checksum"}] | covered | pass | 3 |
| A failed write of the stamp | [{"file":"crates/mu-cli/tests/build_task.rs","test":"build_task_warns_on_a_failed_stamp"}] | covered | pass | 3 |
| A development version passes | [{"file":"scripts/test_change_notes.py","test":"test_the_version_is_a_release_or_a_development_version"}] | covered | pass | 3 |
| A release commit passes | [{"file":"scripts/test_change_notes.py","test":"test_the_version_is_a_release_or_a_development_version"}] | covered | pass | 3 |
| A version that is not released and has no mark | [{"file":"scripts/test_change_notes.py","test":"test_the_version_is_a_release_or_a_development_version"}] | covered | pass | 3 |
| A development version that is too old | [{"file":"scripts/test_change_notes.py","test":"test_the_version_is_a_release_or_a_development_version"}] | covered | pass | 3 |
| A development version that skips a step | [{"file":"scripts/test_change_notes.py","test":"test_the_version_is_a_release_or_a_development_version"}] | covered | pass | 3 |
| The commit of a release | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos"},{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"},{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"},{"file":"scripts/test_config.py","test":"test_one_path_list_decides_the_skip"}] | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `mise run test:config` (round 3)
- exit 0: `mise run test:scripts` (round 3)
- exit 0: `mise run lint:actions` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise exec -- dist plan` (round 3)
- exit 0: `mise run check && mise run docs:check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test build_task -E 'test(=build_task_builds_signs_and_places_mu)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test build_task -E 'test(=build_task_keeps_the_older_mu_after_a_failure)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test build_task -E 'test(=build_task_leaves_an_unchanged_build)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test build_task -E 'test(=build_task_places_a_changed_build)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test build_task -E 'test(=build_task_places_the_mu_that_cargo_built)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test build_task -E 'test(=build_task_stops_on_a_failed_checksum)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test build_task -E 'test(=build_task_warns_on_a_failed_stamp)'` (round 3)
- exit 0: `mise exec -- pytest scripts/test_change_notes.py::test_the_version_is_a_release_or_a_development_version` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_a_push_gets_the_decision_of_a_pull_request` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_ci_ok_covers_every_job` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_ci_skips_rust_by_the_decision_only` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_one_path_list_decides_the_skip` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_build_file_needs_macos` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_doubt_needs_macos` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_file_that_cannot_differ_needs_no_macos` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_file_that_git_cannot_read_is_a_doubt` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_near_miss_needs_no_macos` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_platform_condition_needs_macos` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_removed_condition_needs_macos` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_another_description_asks_for_nothing` (round 3)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_the_line_asks_for_macos` (round 3)

## Dropped

None.

## Lens notes

- verify: The PARTIAL grade of 'One task builds mu for use' comes only from missing tests. The code holds the requirement, and this change touches only the text of one of its scenarios.
- verify: Task 1.1 says that review alone covers the scenario of the build step. The archived change config-tests-to-pytest dropped its test, ci_runs_the_build_task, in row 10 of its table.md. The section Not covered of this design does not list the scenario, and prior.json holds no accepted row for it.
- verify: By a read of ci.yml, the scenario 'CI runs the build task' holds: the job rust has the step mise run build with no if, and neither the step nor the job has continue-on-error.
- verify: test_a_push_gets_the_decision_of_a_pull_request runs no script. It is not a not-our-code finding, because the workflow is the implementation of the requirement, and a wrong edit of its expressions makes the test fail.
- verify: The read checks of tasks 1.3 and 2.4 hold: build.md and changelog.md make each statement.
- verify: The comparison of a push of several commits is the work of dorny/paths-filter. This review relies on row A1 of explore.md for it and did not read the source of the action.
- verify: The task lint:changes accepts the released version for the whole time between two releases. The part Not covered of design.md lists this, and R-2 of prior.json is accepted, so it lowers no grade.
- verify: The step that sets the version of a release is the replacement in .changie.yaml, which this change does not touch. The page contributing/changelog leaves it to review. The task lint:changes refuses a release commit that keeps the old development version.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The change notes decide the number of a release, with `changie next auto`."] | resolved | resolved in round 3 from fixed a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | No requirement and no read check states that the change notes decide the number of a release. D4 leaves the rule to the changelog page, and the read check of task 2.4 also holds for a page that keeps the rule of the phases. |
| R-2 | 1 | 1 | should-fix | deviates-design | wrong-behaviour | ["artifact",["specs/release/spec.md","Requirement: The version between two releases is a development version"],"Between two releases, `Cargo.toml` SHALL hold a development version"] | accepted | ticket: none; reason: The owner accepted the gap. A check that refuses the released version beside a new note can fail the release commit itself. design.md states the gap under Not covered. |  |  | scope? in-change 0.70 | The requirement says that Cargo.toml holds a development version between two releases, but the check accepts the released version for all of that time. If the owner forgets the pull request after v0.2.0, every later commit passes with 0.2.0, and `mu version` of a build from main shows a released number. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Requirement: The version between two releases is a development version"],"nor the next patch, minor or major version after it with `-dev`, THEN the task `lint:changes` SHALL fail"] | resolved | resolved in round 3 from fixed a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | No case tests a development version one past the allowed steps. A task that accepts each later version with `-dev` passes all four scenarios, although the requirement refuses 0.3.0-dev or 0.1.2-dev after v0.1.0. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A push of several commits"],"it compares A with C, so the job `rust` runs on Linux and on macOS"] | resolved | resolved in round 3 from fixed a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | The scenario of a push of several commits needs the filter to compare A with C. Task 1.1 asserts only BASE_COMMIT, which the script uses for the platform conditions. The list of changed files comes from the filter, and no test holds its base empty for a push. If the filter compares only the last commit, mise.toml is missed and the test still passes. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A push of only files with no platform difference"],"the run has the job `rust (ubuntu-latest)` and no job `rust (macos-latest)`"] | resolved | resolved in round 3 from fixed a4c476a4717cd6fc616013316dcdc9d50e38d741 | 1 |  |  | The THEN of a push with no platform difference is a run with rust (ubuntu-latest), no rust (macos-latest) and a green ci-ok. The named tests stop at the output of the job affected, and none reads the matrix. The only proof on a real run is a plain bullet under Workflow follow-up, which no task tracks. |
| R-6 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One task builds mu for use"] | fixed | fdfcb7b1425c0fc0ab5cd61ae4a0b211e4e32005 | 3 |  |  | the requirement 'One task builds mu for use' is PARTIAL: The code holds the whole requirement. Two scenarios lack a test. 'CI runs the build task': no test fails if the step `mise run build` goes away or gets an `if` or `continue-on-error`. Task 1.1 leaves it to review alone, but `## Not covered` of design.md does not list it. 'A failed step keeps the older file': no case makes the copy fail, because a cargo with no output already fails at the checksum. Fix: assert the step and the absent keys in scripts/test_config.py, and add the case ("cp", "exit 1") to build_task_keeps_the_older_mu_after_a_failure. Or the owner accepts review alone for them. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .github/workflows/ci.yml | 1d7ce2c381f43efdcdeab887aba465291e3d5683 | sha256:f1959c8242cc6f069e8d0918899c3763b9efc3135546262ed94cf965426a698b |
| Cargo.lock | 702d13570758a40c0ed3144d1f342661f091f39b | sha256:c68db529fe1ad3e5d16c851e6933a8c723280473e291d2b7577f9a08d9f32003 |
| Cargo.toml | af30384e5135b7a19c4317e1af9adbd10feb39a3 | sha256:ba9a566501e3addc1d2d7100aedc76134d6e33b1d25e54b5812276ae8af09918 |
| docs/src/content/docs/contributing/build.md | 2f352b8211caeec3288fba94094973339f009188 | sha256:1d226fddd70611677611b751cfaa8d765e5eca8d9c533e1284292d4b7d101772 |
| docs/src/content/docs/contributing/changelog.md | b96d046a4583e73eadccb09a67937c10d6d02b25 | sha256:9f52531058864776ca09ccd5727f1e20798f74a37084cb92a38d9870b7c758d9 |
| hk.pkl | a6ca0cd3ebf3495651c2543b752606480b796414 | sha256:9cd99240fdb77ffcdfa0f619d83740995a10cae376b241e07c58f72d1e121fb9 |
| mise.toml | 504d524488607853f7ec1cc4e5f79b6f13e5211f | sha256:f5ed071baa2d9f80ab8b3aadce8d7f5bdee3a6719a74405ec5f6737e7d6b4361 |
| openspec/changes/push-macos-where-needed/.openspec.yaml | bec667d4c9cc9386f902cd69655913794777d834 |  |
| openspec/changes/push-macos-where-needed/clarify.md | 700ac26c7a3f57e33bc03177d27d6d49fff866bd |  |
| openspec/changes/push-macos-where-needed/design.md | 3407e01557fef87d91e51d3c703c6297960af821 |  |
| openspec/changes/push-macos-where-needed/explore.md | 2050981e504c98aefee0b73a5ff84176c57d20db |  |
| openspec/changes/push-macos-where-needed/proposal.md | 035418d33c6343fb194f764f00dcc46ea0db719a |  |
| openspec/changes/push-macos-where-needed/specs/developer-workflow/spec.md | fd7224d52fa262c472b13b08ad119256d0881bf3 |  |
| openspec/changes/push-macos-where-needed/specs/release/spec.md | 005b4f0d719e8f89075f8069f09a72500a0f91c0 |  |
| openspec/changes/push-macos-where-needed/tasks.md | sha256:6da2234cf899dee96d391cc2c04aa2250e73e7550906cf28b405049206b314f4 |  |
| openspec/review.json | absent |  |
| scripts/rust_check.py | 46d18ae310905a75e3695d0be23a12a999600fee | sha256:bd9ceccb1322230408915585ec127f19132d419d3bbd643afda7423d2006e15a |
| scripts/rust_systems.py | a36846563716c72cc747f1769e8adaede3536157 | sha256:99a56422c64c297ab8edc08e0ed4a0879b4c2c2b38edefa59955d8d2bb1eac29 |
| scripts/test_change_notes.py | c70942ebd7a5596add506113bbf4f513de636406 | sha256:71b1498f064d2243ccfdd538f46019bd2b2c7cedf5917bebd0f09fe9d79ac4ce |
| scripts/test_config.py | 852e8226adc13bf4c201c3b0784aba199e2d08ec | sha256:06e85c112af36aa52b261fa2b00ae1e1af1c55dc78d846b22d3b2366ab8c2f23 |
| scripts/test_rust_systems.py | 134a7f2cd19154edec81aa410092e6cff4195093 | sha256:347a8677465aba32b6edcd1aa363c2a14cbf9afbedf0b91aa785cf54b614fb5b |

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
