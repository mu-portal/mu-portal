---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2027-01-02T01:31:00+00:00
head: cb0c239c4cebcaf9805c724a4c9524bdf4d82739
round: 5
next_id: 26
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
| R-20 | verify | blocker | the requirement 'The version of a build' is PARTIAL: The code holds, and the scenario `A build with no value` is proved. The scenario `A development build` has no test that fails without its behavior: if `version()` reads another variable or passes `None`, `version_with_a_value` and `version_verb` still pass. The cause is the same as in the accepted row R-20, and the code needs no fix. | review > requirement — "The version of a build" |
| R-21 | verify | blocker | the requirement 'Version output' is PARTIAL: The code holds, and the form of the line, the flag, the dirty mark and `unknown` are proved. For the scenario `Version verb`, the one test takes the version from the function under test. It passes if the line keeps `CARGO_PKG_VERSION`, because no recorded test run sets `MU_VERSION`. The cause is the same as in the accepted row R-21, and the code needs no fix. | review > requirement — "Version output" |
| R-22 | verify | blocker | the requirement 'Verbose version output' is PARTIAL: The code holds, and both scenarios are proved. The part `the name and the version of the build` of the sentence has no test: `version_verbose_labels` skips the first line, so a wrong name or version there passes. I2 of design.md records this gap. The cause is the same as in the accepted row R-22, and the code needs no fix. | review > requirement — "Verbose version output" |
| R-23 | verify | blocker | the requirement 'The build task gives the development version' is PARTIAL: The code agrees with each part of the sentence. No scenario has a test that fails without its behavior: the tests of the task run only its `run` script, never its `env`. The recorded `mise run build` has one Fixed note and asserts no version. design.md D5 leaves the three scenarios to review alone and a run by hand, and the owner accepted this gap as R-23. The code needs no fix. | review > requirement — "The build task gives the development version" |
| R-24 | verify | blocker | the requirement 'CI skips the Rust job for a change of only skipped paths' is PARTIAL: The code agrees with the sentence and with each scenario. Four scenarios have a part that no test checks: the empty `token`, the filter step with no condition, `!github.event.changes.base` in the condition of the step `merge`, and the pattern `!openspec/**`. Each can be removed and every recorded run still passes. The owner accepted the gap in the tests as R-24. The code needs no fix. | review > requirement — "CI skips the Rust job for a change of only skipped paths" |
| R-25 | verify | blocker | the requirement 'Cargo.toml holds the released version' is PARTIAL: The files at head are right: Cargo.toml and both lock files hold 0.2.0, which is the newest version file, with an unreleased note after it. No release step sets a development version. The grade is below MET only for the test: the scenario 'A change after a release' has none, and each recorded run still passes with 0.2.1-dev in Cargo.toml. A test could check it before the merge, so no post-merge row applies. The owner removed that check on purpose (C3, D4) and accepted this gap in row R-25, so the code needs no fix. | review > requirement — "Cargo.toml holds the released version" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-3 | blocker | accepted | The owner wants no test that only guards the spelling of MU_VERSION. Unit tests prove the choice, and a hand run of the build task showed both numbers. |  |
| R-6 | suggestion | accepted | The owner keeps the computation in the env of the task build; design D1 records why the run script was rejected. |  |
| R-7 | blocker | accepted | The owner wants no test that only guards the spelling of MU_VERSION. Unit tests prove the choice, and a hand run of the build task showed both numbers. |  |
| R-9 | blocker | accepted | The owner keeps the files of Changie in the skip filter. The spec no longer claims that a skipped path cannot change the result, and D7 states the limit. |  |
| R-20 | blocker | accepted | The owner wants no test that only guards the spelling of MU_VERSION. Unit tests prove the choice, and a hand run of the build task showed both numbers. |  |
| R-21 | blocker | accepted | The owner wants no test that only guards the spelling of MU_VERSION. Unit tests prove the choice, and a hand run of the build task showed both numbers. |  |
| R-22 | blocker | accepted | The owner wants no test that only guards the spelling of MU_VERSION. Unit tests prove the choice, and a hand run of the build task showed both numbers. |  |
| R-23 | blocker | accepted | The owner wants no test of how Changie or mise works, and removed the check of the version in Cargo.toml. Review and a hand run cover these scenarios. |  |
| R-24 | blocker | accepted | The owner keeps the files of Changie in the skip filter. The spec no longer claims that a skipped path cannot change the result, and D7 states the limit. |  |
| R-25 | blocker | accepted | The owner wants no test of how Changie or mise works, and removed the check of the version in Cargo.toml. Review and a hand run cover these scenarios. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | cdd682fe77f4500f34136a9f66d509ca37efcc7d | e3427133ecee9535504000102326397e443d5832eb8c8fe217845991914e69d7 | c3df51b89c32 | changes-requested | 6 | 0 | 0 | 0 |  |
| 2 | plan | check | 4852785f294d746b1d166453360c956a60c5c9a6 | 247709cad61afeea403f02ae493b2efa73f26a170f6ff4f5510fc5315c88022a | 56425015639c | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 02fb582d940a461cd9ba71bc42f445d95f3b2bc0 | f74ee5ec383790b9de0e6d769222a680cc8178c2fcf317394df873e7f55f9ec4 | 56425015639c | changes-requested | 10 | 0 | 1 | 4 |  |
| 4 | implementation | pass | 5011ad0bed56caff30c1f468244bee7984d42b66 | 720c62eea912e0363f00a16a17c10ecc7f61d7525d3796fba33a67249bc50842 | a52a8e866988 | approve-with-notes | 0 | 6 | 0 | 2 |  |
| 5 | implementation | narrow | cb0c239c4cebcaf9805c724a4c9524bdf4d82739 | 720c62eea912e0363f00a16a17c10ecc7f61d7525d3796fba33a67249bc50842 | a52a8e866988 | approve-with-notes | 0 | 6 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The version of a build | PARTIAL | crates/mu-cli/src/build_info.rs:49 — "version_of(option_env!("MU_VERSION"))"; crates/mu-cli/src/build_info.rs:42 — "recorded(value).unwrap_or(env!("CARGO_PKG_VERSION"))"; crates/mu-cli/src/build_info.rs:144 — "assert_eq!(version_of(Some("0.3.0-dev")), "0.3.0-dev");"; crates/mu-cli/src/build_info.rs:150 — "assert_eq!(version_of(value), env!("CARGO_PKG_VERSION"), "{value:?}");" | The code holds, and the scenario `A build with no value` is proved. The scenario `A development build` has no test that fails without its behavior: if `version()` reads another variable or passes `None`, `version_with_a_value` and `version_verb` still pass. The cause is the same as in the accepted row R-20, and the code needs no fix. | 5 |
| Version output | PARTIAL | crates/mu-cli/src/build_info.rs:102 — "static LINE: LazyLock<String> = LazyLock::new(\|\| THIS.line(version()));"; crates/mu-cli/src/lib.rs:87 — "version = build_info::version_line(),"; crates/mu-cli/tests/cli.rs:151 — "let start = format!("mu {} (", build_info::version());"; crates/mu-cli/tests/cli.rs:163 — "assert_eq!(flag.stdout, mu(&["version"]).stdout);"; crates/mu-cli/src/build_info.rs:162 — "assert_eq!(build.line("1.2.3"), "1.2.3 (abc1234-dirty 2026-12-01)");" | The code holds, and the form of the line, the flag, the dirty mark and `unknown` are proved. For the scenario `Version verb`, the one test takes the version from the function under test. It passes if the line keeps `CARGO_PKG_VERSION`, because no recorded test run sets `MU_VERSION`. The cause is the same as in the accepted row R-21, and the code needs no fix. | 5 |
| Verbose version output | PARTIAL | crates/mu-cli/src/build_info.rs:109 — "format!("mu {}\\n{}", version(), THIS.details())"; crates/mu-cli/build.rs:13 — "let by = if std::env::var_os("CI").is_some() {"; crates/mu-cli/tests/cli.rs:174 — ".skip(1)"; crates/mu-cli/tests/cli.rs:195 — "assert_eq!(facts["by"], by);" | The code holds, and both scenarios are proved. The part `the name and the version of the build` of the sentence has no test: `version_verbose_labels` skips the first line, so a wrong name or version there passes. I2 of design.md records this gap. The cause is the same as in the accepted row R-22, and the code needs no fix. | 5 |
| The build task gives the development version | PARTIAL | mise.toml:46 — "then v=$(changie next auto --prerelease dev); else v=$(changie next patch --prerelease dev); fi && echo "${v#v}""; crates/mu-cli/src/build_info.rs:49 — "version_of(option_env!("MU_VERSION"))"; crates/mu-cli/tests/support/mod.rs:520 — "mise["tasks"][task]["run"]" | The code agrees with each part of the sentence. No scenario has a test that fails without its behavior: the tests of the task run only its `run` script, never its `env`. The recorded `mise run build` has one Fixed note and asserts no version. design.md D5 leaves the three scenarios to review alone and a run by hand, and the owner accepted this gap as R-23. The code needs no fix. | 5 |
| CI skips the Rust job for a change of only skipped paths | PARTIAL | .github/workflows/ci.yml:34 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; .github/workflows/ci.yml:68 — "token: ''"; .github/workflows/ci.yml:77 — "- '!openspec/**'"; .github/workflows/ci.yml:121 — "if: needs.affected.outputs.rust != 'false'"; scripts/test_config.py:79 — "assert rust["if"] == "needs.affected.outputs.rust != 'false'""; scripts/test_config.py:129 — "assert steps["merge"]["if"].startswith("github.event_name == 'pull_request' && ")" | The code agrees with the sentence and with each scenario. Four scenarios have a part that no test checks: the empty `token`, the filter step with no condition, `!github.event.changes.base` in the condition of the step `merge`, and the pattern `!openspec/**`. Each can be removed and every recorded run still passes. The owner accepted the gap in the tests as R-24. The code needs no fix. | 5 |
| Cargo.toml holds the released version | PARTIAL | Cargo.toml:7 — "version = "0.2.0""; .changes/v0.2.0.md:1 — "## v0.2.0 - 2027-01-01"; .changie.yaml:34 — "- path: Cargo.toml"; docs/src/content/docs/contributing/changelog.md:93 — "`Cargo.toml` holds the version of the newest release. Only a release commit changes it"; design.md > D4: `lint:changes` checks no version — "The rule that only a release commit changes the version is enforced by review alone." | The files at head are right: Cargo.toml and both lock files hold 0.2.0, which is the newest version file, with an unreleased note after it. No release step sets a development version. The grade is below MET only for the test: the scenario 'A change after a release' has none, and each recorded run still passes with 0.2.1-dev in Cargo.toml. A test could check it before the merge, so no post-merge row applies. The owner removed that check on purpose (C3, D4) and accepted this gap in row R-25, so the code needs no fix. | 5 |
| A release commit gets the Rust check on both systems | MET | scripts/rust_systems.py:61 — "if not name.startswith(KNOWN_FOLDERS):"; scripts/rust_systems.py:93 — "return f"{name!r} can change the build""; .github/workflows/ci.yml:34 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; .github/workflows/ci.yml:136 — "&& '["ubuntu-latest"]' \|\| '["ubuntu-latest", "macos-latest"]') }}"; scripts/test_rust_systems.py:150 — ""Cargo.toml","; scripts/test_rust_systems.py:165 — "assert path in reason"; scripts/test_config.py:133 — "assert rust["strategy"]["matrix"]["os"] == (" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The commit of a release | [{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos[Cargo.toml]"},{"file":"scripts/test_rust_systems.py","test":"test_a_build_file_needs_macos[Cargo.lock]"},{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"},{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"}] | covered | pass | 4 |
| A development build | [{"file":"crates/mu-cli/src/build_info.rs","test":"version_with_a_value"}] | partial | pass | 5 |
| A build with no value | [{"file":"crates/mu-cli/src/build_info.rs","test":"version_without_a_value"},{"file":"crates/mu-cli/tests/cli.rs","test":"version_verb"}] | covered | pass | 5 |
| Version verb | [{"file":"crates/mu-cli/tests/cli.rs","test":"version_verb"}] | partial | pass | 5 |
| Version flag | [{"file":"crates/mu-cli/tests/cli.rs","test":"version_flag_matches_verb"}] | covered | pass | 5 |
| A build with uncommitted changes | [{"file":"crates/mu-cli/src/build_info.rs","test":"dirty_build_line"}] | covered | pass | 5 |
| A build without git data | [{"file":"crates/mu-cli/src/build_info.rs","test":"build_without_git"}] | covered | pass | 5 |
| The verbose lines | [{"file":"crates/mu-cli/tests/cli.rs","test":"version_verbose_labels"}] | covered | pass | 5 |
| A CI build | [{"file":"crates/mu-cli/tests/cli.rs","test":"version_verbose_labels"}] | covered | pass | 5 |
| No note |  | missing | not-run | 5 |
| A note that raises the minor number |  | missing | not-run | 5 |
| A bad note |  | missing | not-run | 5 |
| The decision is to run unless the answer is no | [{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"}] | partial | pass | 5 |
| A push to main gets the same decision | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"}] | partial | pass | 5 |
| A pull request is compared with the commit that it merges into | [{"file":"scripts/test_merged_base.py","test":"test_the_test_merge_names_its_first_parent"},{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"}] | covered | pass | 5 |
| A commit of another shape keeps the recorded base | [{"file":"scripts/test_merged_base.py","test":"test_the_first_parent_is_no_head"},{"file":"scripts/test_merged_base.py","test":"test_another_shape_of_the_commit_names_no_base"}] | covered | pass | 5 |
| A change of the base branch keeps the recorded base | [{"file":"scripts/test_config.py","test":"test_a_push_gets_the_decision_of_a_pull_request"}] | partial | pass | 5 |
| The job rust follows the decision | [{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"}] | covered | pass | 5 |
| A change of only the OpenSpec configuration | [{"file":"scripts/test_config.py","test":"test_ci_skips_rust_by_the_decision_only"},{"file":"scripts/test_config.py","test":"test_ci_ok_covers_every_job"}] | partial | pass | 5 |
| A change after a release |  | missing | not-run | 5 |

### Not run

- No note: No test reads the env of the task, and the tree of the recorded `mise run build` holds one Fixed note, so that run takes the other branch.
- A note that raises the minor number: No test and no recorded run builds with a note of the kind Added.
- A bad note: No test and no recorded run starts the task with a note of an unknown kind.
- A change after a release: No test and no recorded run compares the version in Cargo.toml with the newest version file. D4 and task 3.1 leave the scenario to review alone.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/^build_info::|version_/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=build_info::tests::version_with_a_value)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=build_info::tests::version_without_a_value)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=build_info::tests::dirty_build_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=build_info::tests::build_without_git)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked --test cli -E 'test(=version_verb)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked --test cli -E 'test(=version_flag_matches_verb)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --locked --test cli -E 'test(=version_verbose_labels)'` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `mise run build` (round 5)
- exit 0: `mise run test:scripts` (round 5)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py` (round 5)
- exit 0: `mise run lint:changes` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_config.py::test_ci_skips_rust_by_the_decision_only'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_config.py::test_a_push_gets_the_decision_of_a_pull_request'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_config.py::test_ci_ok_covers_every_job'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_merged_base.py::test_the_test_merge_names_its_first_parent'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_merged_base.py::test_the_first_parent_is_no_head'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_merged_base.py::test_another_shape_of_the_commit_names_no_base'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_rust_systems.py::test_a_build_file_needs_macos[Cargo.toml]'` (round 5)
- exit 0: `mise exec -- pytest 'scripts/test_rust_systems.py::test_a_build_file_needs_macos[Cargo.lock]'` (round 5)

## Dropped

None.

## Lens notes

- verify: The commit after the approval changes only build.md. No code or test of the three requirements changed, so each grade has the same cause as the accepted rows R-20, R-21 and R-22. The test findings behind them are the accepted rows R-3 and R-7. There is no new evidence, so this envelope raises none of them again.
- verify: The whole of build.md was read at head. It agrees with the delta specs, design.md and the part Not covered. Both statements of the read check of task 4.2 hold: see lines 99, 101 and 239. The read check of task 4.1 holds too: see lines 93 and 137 to 144 of changelog.md.
- verify: build.md line 143 says that the task `client` builds `mu` only if the source or the version of the build changed. A new commit with no change of the source also compiles `mu-cli` again, because build.rs watches the commit of HEAD. This was so before the change, and it has no effect on a result.
- verify: The commit of this round changes only docs/src/content/docs/contributing/build.md. No code and no test of the two requirements changed, so the gaps in the tests are those of the accepted rows R-23 and R-24. No new finding follows from them.
- verify: The wrong result that R-24 named is no longer a breach of the requirement. Its sentence now says only that the filter names the skipped paths, and D7 records that the filter keeps the files of Changie.
- verify: D1, D2, D6 and D7 hold at head: the entry is in the env of the task build, the command asks only for a .yaml note, the job rust checks out the whole repository, and only ci.yml holds the list.
- verify: Batch 1 judges the page build.md and the read checks, so this envelope makes no statement about them.
- verify: The grade of 'Cargo.toml holds the released version' repeats the accepted row R-25. This round found no new evidence against the code: the grade is below MET only because the scenario has no test, which the owner chose in C3 of explore.md and D4 of design.md.
- verify: The changed page docs/src/content/docs/contributing/build.md agrees with this requirement: line 99 says that Cargo.toml holds the version of the newest release. Batch 1 reads the whole page.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The build task gives the development version"],"IF Changie fails, THEN the task SHALL fail with the message of Changie."] | resolved | resolved in round 3 from fixed 3d279faf351958ddbb16217556056a20c1159d7e | 1 |  |  | The CI job rust runs `mise run build` in a checkout that leaves out `.changie.yaml` and `.changes/`. Changie has no settings and no version files there, so the task cannot give the next version and the job fails. D1 says that no CI job needs Changie, and no decision or task changes ci.yml. |
| R-2 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: The build task gives the development version"],"With no unreleased note, the number SHALL be the next patch version."] | resolved | resolved in round 3 from fixed 3d279faf351958ddbb16217556056a20c1159d7e | 1 |  |  | CI job `rust` runs `mise run build` in a checkout without `.changie.yaml` and `.changes/`. Changie refuses that tree, so the task and the job fail on each pull request that runs the job. D1 says that no CI job needs Changie. |
| R-3 | 1 | 3 | blocker | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: The version line, the flag and the verbose text show the same version."] | accepted | ticket: none; reason: The owner wants no test that only guards the spelling of MU_VERSION. Unit tests prove the choice, and a hand run of the build task showed both numbers. | 1 | operator override | scope? in-change 0.93; severity? should-fix 0.76 | I2 says that the verbose text shows the same version, but neither named test reads it, and `version_verbose_labels` skips its first line. If `verbose()` keeps `CARGO_PKG_VERSION`, all tests pass and a development build shows two versions. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","3. The version in Cargo.toml"],"Delete the version check of `lint:changes` and its test in `scripts/test_change_notes.py`."] | resolved | resolved in round 3 from fixed 3d279faf351958ddbb16217556056a20c1159d7e | 1 |  |  | Task 3.2 verifies the released version in `Cargo.toml` with `lint:changes`, but task 3.1 deletes the version check of that task. The command passes with any version, such as `0.2.1-dev`, and it does not run the macOS test that 3.2 names. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D3: One function gives the version of the build"],"`build_info` gets a public function that returns the value of `option_env!(\\"MU_VERSION\\")`, or `env!(\\"CARGO_PKG_VERSION\\")` with no value or an empty one."] | resolved | resolved in round 3 from fixed 3d279faf351958ddbb16217556056a20c1159d7e | 1 |  |  | D3 plans one function with no input that reads `option_env!` at compile time. In one build, the two unit tests cannot pass it a value, an empty value and no value, so the empty edge of I1 has no test that can reach it. |
| R-6 | 1 | 1 | suggestion | deviates-design |  | ["artifact",["design.md","Reuse"],"The entry follows the `env` of the task `lint:specs` in `mise.toml`, with the `exec` function of mise."] | accepted | ticket: none; reason: The owner keeps the computation in the env of the task build; design D1 records why the run script was rejected. |  |  |  | The Reuse row names a static `env` entry, but the closest pattern is the `run` script of `build`, which already computes values and has a stand-in test harness. D1 gives no reason against it. |
| R-7 | 3 | 3 | blocker | deviates-design | false-test | ["path","crates/mu-cli/tests/cli.rs",151] | accepted | ticket: none; reason: The owner wants no test that only guards the spelling of MU_VERSION. Unit tests prove the choice, and a hand run of the build task showed both numbers. |  | operator override | scope? in-change 0.89; severity? should-fix 0.67 | `version_verb` takes its expected version from `build_info::version()`, the function that the version line uses. If `version()` reads a misspelled variable or ignores `MU_VERSION`, both sides change together and each test passes. No recorded run sets `MU_VERSION` for a test, so a version line that keeps `CARGO_PKG_VERSION` passes too. |
| R-8 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","2. The build task and CI"],"- [ ] 2.2 Remove the sparse checkout of the job `rust` and the comments about it from `.github/workflows/ci.yml`"] | resolved | resolved in round 4 from fixed badf2f3a26beb93307f52823c3ff2f9f4d023a04 | 3 |  |  | ver-1.3: Task 2.2 is not done. Its edits of `ci.yml` and `scripts/test_config.py` are at head, and `mise run test:scripts` passed. What no record shows is the last check of the task: that the job `rust` of the pull request passes.; ver-2.2: Task 2.2 is not done. Its edits are at head and `mise run test:scripts` passed, but its check that the job `rust` of the pull request passes is still open.; ver-3.1: Task 2.2 is not done. The workflow and the test file at head hold its edits, so the open part is the proof that the job `rust` of the pull request passes with the whole checkout. |
| R-9 | 3 | 3 | blocker | in-change | unmet-requirement | ["path",".github/workflows/ci.yml",92] | accepted | ticket: none; reason: The owner keeps the files of Changie in the skip filter. The spec no longer claims that a skipped path cannot change the result, and D7 states the limit. |  | operator override | severity? should-fix 0.77 | The job `rust` now runs Changie through `mise run build`, so `.changie.yaml` and `.changes/**` can change its result, but the filter still skips them. A pull request that only removes `auto: patch` from the kind `Fixed`, while a `Fixed` note is unreleased, skips the job. `lint:changes` does not run `changie next auto`, so it does not find the fault. The next pull request that changes code then fails in `mise run build`. |
| R-10 | 3 | 4 | should-fix | in-change | wrong-behaviour | ["path",".coderabbit/instructions/no-rust-for-text.md",10] | resolved | resolved in round 4 from fixed badf2f3a26beb93307f52823c3ff2f9f4d023a04 | 3 |  |  | The instruction of the CodeRabbit review still says that `ci.yml` holds two copies of the list of skipped paths. This change removed the second copy, so the reviewer is told to flag each correct edit of the one list. |
| R-20 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The version of a build"] | accepted | ticket: none; reason: The owner wants no test that only guards the spelling of MU_VERSION. Unit tests prove the choice, and a hand run of the build task showed both numbers. |  | operator override |  | the requirement 'The version of a build' is PARTIAL: The code holds. The scenario `A development build` has no test that fails without its behavior: if `version()` passes `None` or reads another variable, `version_with_a_value` and `version_verb` still pass. See ver-1. |
| R-21 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Version output"] | accepted | ticket: none; reason: The owner wants no test that only guards the spelling of MU_VERSION. Unit tests prove the choice, and a hand run of the build task showed both numbers. |  | operator override |  | the requirement 'Version output' is PARTIAL: The code holds, and the flag, the dirty mark and `unknown` are proved. For `Version verb`, the one test takes the version from the function under test, and it passes if the line keeps `CARGO_PKG_VERSION`. See ver-1. |
| R-22 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Verbose version output"] | accepted | ticket: none; reason: The owner wants no test that only guards the spelling of MU_VERSION. Unit tests prove the choice, and a hand run of the build task showed both numbers. |  | operator override |  | the requirement 'Verbose version output' is PARTIAL: The code holds, and the labels and `by` are proved. The part `the name and the version of the build` has no test that fails if `verbose()` keeps `CARGO_PKG_VERSION`, because no recorded run sets `MU_VERSION`. See ver-2. |
| R-23 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The build task gives the development version"] | accepted | ticket: none; reason: The owner wants no test of how Changie or mise works, and removed the check of the version in Cargo.toml. Review and a hand run cover these scenarios. |  | operator override |  | the requirement 'The build task gives the development version' is PARTIAL: The code agrees with the sentence, but no test fails without the behavior of any of the three scenarios. The tests of the task in crates/mu-cli/tests/build_task.rs run only its `run` script and never its `env`. If the `env` entry is removed, or if the choice between `auto` and `patch` is wrong, each verification run still passes. A test can check this before the merge: run the command of the entry with the real Changie in a made-up tree, as scripts/test_change_notes.py does for `lint:changes`, with no note, an `Added` note and a note of an unknown kind. A recorded run of the three cases with their output is the other proof. |
| R-24 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"CI skips the Rust job for a change of only skipped paths"] | accepted | ticket: none; reason: The owner keeps the files of Changie in the skip filter. The spec no longer claims that a skipped path cannot change the result, and D7 states the limit. |  | operator override |  | the requirement 'CI skips the Rust job for a change of only skipped paths' is PARTIAL: The code breaks this part: 'SHALL name the skipped paths, each of which cannot change the result of the Rust check.' Input: a pull request that only removes `auto: patch` from the kind `Fixed` in `.changie.yaml`, while a `Fixed` note is unreleased. The filter skips the job `rust`, but `mise run build` in that job would fail (ver-1). Tests are missing too: none checks the empty `token`, the patterns of the filter, such as `!openspec/**`, or that the filter step has no condition. |
| R-25 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Cargo.toml holds the released version"] | accepted | ticket: none; reason: The owner wants no test of how Changie or mise works, and removed the check of the version in Cargo.toml. Review and a hand run cover these scenarios. |  | operator override |  | the requirement 'Cargo.toml holds the released version' is PARTIAL: The state at head is right: Cargo.toml and both lock files hold 0.2.0, the newest version file, and only `changie merge` writes the version. The grade is below MET only for the test. The scenario 'A change after a release' has no test: with 0.2.1-dev in Cargo.toml, each recorded run still passes. A test could check it before the merge, so no post-merge row applies. The owner removed that check on purpose (C3 of explore.md, D4), so the code needs no fix. The owner decides: accept review alone as the proof of this requirement, or bring back a check. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Fixed-20270101-194841.038.yaml | 91d161bf1d2fbb8eb8ad0615fbcb9c73f88b6574 | sha256:8f444a5884eadadafa1da45eac0e6242b18e2b1713759ab2c859d7c55b606930 |
| .coderabbit/instructions/no-rust-for-text.md | c6476f76775fb6bd37a28cec56521cbe36e4847b | sha256:633a4af6b616e0a46d2bebb69890f31f499436afc06dac2a2773a1f8a8c2e625 |
| .github/workflows/ci.yml | eb45a339cee221bc4535704db9b7fa74f87c0a7a | sha256:13c6a9dcbb5faeef2fd419a9d570a193cf6a2bf270f1cfcd5fd4f13597fe405b |
| Cargo.lock | d1bd1c76f4d3418f80443c31a7b4655d9b805832 | sha256:08161be11e244c37cbba8ed420d651fc87217ca5fc152a69585288a0dc447759 |
| Cargo.toml | 1f0fc65054cb600e553545ac3ceda71688635984 | sha256:38c10b70400efae4adb0bc7379fdeab4d473ef41272f6be34e4324fe91210462 |
| crates/mu-cli/src/build_info.rs | 9509b34f0b0ccdeaec5f3d4122974cdb3c85910b | sha256:50ba3cb4fb243749750045954c7cb947ba4e2abd54c0e2b841a39368a477a699 |
| crates/mu-cli/tests/cli.rs | 623f5dc63c91890ddc424dcda72265da048d6072 | sha256:62eda7f0496e86a24c65a2d194dbeed81173f22937007d65d7547b7368aca241 |
| docs/src/content/docs/contributing/build.md | 591646ad1ee8d10fa2e8c17040f78b7628bdbfc9 | sha256:190f187c44100e65d87c7258dfe440f23d6cddf72ce5b45287c717b0fc646483 |
| docs/src/content/docs/contributing/changelog.md | d3fde9a26b997b6cc86345535d2671e42235855b | sha256:56f368fd2040f982cd65ea9331fd98e2e8c8afbf189383544717649998315645 |
| mise.toml | 43d5ff2b12809dd5f64e515f3dfc7b225e17503b | sha256:34f684e82f9cfa983af336075c5078883fedf31a1abcb5f92900ab7ee468ca47 |
| openspec/changes/computed-dev-version/.openspec.yaml | 2a154f27428b35da2b8b35b1b83201e88ce23365 |  |
| openspec/changes/computed-dev-version/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/computed-dev-version/design.md | 7fc9dcb7dd08b3518c2f6aaeb27ee5e3ede194d6 |  |
| openspec/changes/computed-dev-version/explore.md | f31f3b6cbf944dcbe2e50b492b2919f8d2a9a441 |  |
| openspec/changes/computed-dev-version/proposal.md | 1ec51a1fb1071bf11109cce304e4512a916c5db2 |  |
| openspec/changes/computed-dev-version/specs/cli-entrypoint/spec.md | b890584073b37a5d0464e4fc822f1cf8dd604d2b |  |
| openspec/changes/computed-dev-version/specs/developer-workflow/spec.md | 9cbd6c8ecb092f773b7454d740d0bba4e4ef7797 |  |
| openspec/changes/computed-dev-version/specs/release/spec.md | 601348a91a2068a41a0f40f2ab6503e92fb4c11f |  |
| openspec/changes/computed-dev-version/tasks.md | sha256:742d6b698b3cb67fdd7febeedf89116e1bc79e73cb1851eaaac80b132bc325dc |  |
| openspec/review.json | absent |  |
| scripts/test_change_notes.py | 9b0bb70473c23aacf782a305a7d6a1d4638ac4d9 | sha256:46a0305daedca65694376f97c50acaee8060a49b77c63eed4632ab6a6c3076d8 |
| scripts/test_config.py | 39c87ca2a9ea177f7ea2138907046fc2559258ef | sha256:54d1701abb2079669055c4691af982d6fe80f7cbc0d65211883d2c8cec75d68f |
| spikes/Cargo.lock | e8832b53b1705da8426845cf72559a7b0347c8d9 | sha256:e5bd36a6f034de9975b9162febda3474ad02f6cf478924c6acb1151a661fbf43 |

## Plan review (2027-01-02)

Verdict approve at head 4852785f294d746b1d166453360c956a60c5c9a6.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
