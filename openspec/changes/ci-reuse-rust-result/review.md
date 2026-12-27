---
verdict: changes-requested
phase: implementation
plan: skipped
reviewed_at: 2026-12-27T18:52:12+00:00
head: e6379a5d15b192a580036d04b24809c1081f8744
round: 2
next_id: 5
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
| R-1 | verify | blocker | in-change | An answer of GitHub that is valid JSON without the expected fields stops the script with a KeyError or a TypeError. main catches only Refused, so the step and the job affected fail, and the changed files do not decide. The result is a red ci-ok, never a false green one. | scripts/earlier_rust.py:34 — "runs = answer["check_runs"]" | Turn an answer with a missing or wrong field into Refused, for example by catching KeyError and TypeError around the reads in check_passed. Add a case to test_the_output_of_the_script whose gh prints {} with the status 0 and expects passed=false. |  | severity? should-fix 0.66 | unmet-requirement |
| R-4 | verify | blocker | in-change | the requirement 'A doubt runs the Rust check' is PARTIAL: Two parts are missing. The code: the requirement says 'the job `affected` SHALL leave the decision to the changed files' after 'an answer that is incomplete or not readable'. For the answer {} with the status 0, the script stops with a KeyError, so the job affected fails and the changed files do not decide (ver-1). The tests: the scenario 'GitHub does not answer' says 'it prints the reason', and no test fails when that print is removed (ver-2). The other scenarios hold and have tests. | review > requirement — "A doubt runs the Rust check" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-2 | verify | should-fix | in-change | The scenario 'GitHub does not answer' says that the check prints the reason, but the test asserts only the exit status and the output file. The test still passes if the print of the reason is removed. | scripts/test_earlier_rust.py:140 — "assert written.read_text() == f"{output}\\n"" | Give each case of test_the_output_of_the_script an expected message and assert that script.stderr holds it, such as 'GitHub did not answer' for the status 1, as scripts/test_rust_check.py does. |  | scope? beyond-scope 0.84 | false-test |
| R-3 | verify | should-fix | in-change | covered row 'The run that asks does not count' has no verification run | review > not-run — "The run that asks does not count" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | af02e61e592ae0e01264ce269bf3edbf8a927dab | e58d364a43daa40e075eb8be2b6881382be7b96e7efeba4dfcfa781b5996931e | c09990c2f5e8 | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | e6379a5d15b192a580036d04b24809c1081f8744 | caf3e7200830a7cb0134abbd976979e7096a69473a73106b6ddc7e6b07f9339f | c09990c2f5e8 | changes-requested | 4 | 0 | 0 | 0 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An edit of a pull request keeps the run in progress | MET | .github/workflows/ci.yml:19 — "cancel-in-progress: ${{ github.event.action != 'edited' \|\| github.event.changes.base != null }}"; crates/mu-cli/tests/repo_config.rs:1355 — "serde_json::json!({"group": CI_GROUP, "cancel-in-progress": CI_CANCEL})" |  | 2 |
| An edit reuses a passed Rust result | MET | .github/workflows/ci.yml:32 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; .github/workflows/ci.yml:64 — "if: github.event.action == 'edited' && !github.event.changes.base"; scripts/earlier_rust.py:61 — "if run["id"] > oldest_pass and run["conclusion"] not in {"success", "skipped"}:"; scripts/test_earlier_rust.py:56 — "pytest.param([PASSED, SKIPPED], id="a later run skipped the job"),"; scripts/test_earlier_rust.py:111 — "pytest.param("success", 0, "passed=true", id="a pass"),"; crates/mu-cli/tests/repo_config.rs:590 — "\|\| step["if"] != EARLIER_CONDITION" |  | 2 |
| A doubt runs the Rust check | PARTIAL | scripts/earlier_rust.py:59 — "if run["conclusion"] in FAILED:"; scripts/earlier_rust.py:34 — "runs = answer["check_runs"]"; scripts/test_earlier_rust.py:98 — "assert reason in str(refused.value)"; scripts/test_earlier_rust.py:140 — "assert written.read_text() == f"{output}\\n"" | Two parts are missing. The code: the requirement says 'the job `affected` SHALL leave the decision to the changed files' after 'an answer that is incomplete or not readable'. For the answer {} with the status 0, the script stops with a KeyError, so the job affected fails and the changed files do not decide (ver-1). The tests: the scenario 'GitHub does not answer' says 'it prints the reason', and no test fails when that print is removed (ver-2). The other scenarios hold and have tests. | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The workflow states when it cancels | crates/mu-cli/tests/repo_config.rs: each_commit_on_main_keeps_its_run | covered | pass | 2 |
| Each system passed | scripts/test_earlier_rust.py: test_a_passed_commit[each system passed], test_the_output_of_the_script[a pass] | covered | pass | 2 |
| A later run skipped the job | scripts/test_earlier_rust.py: test_a_passed_commit[a later run skipped the job] | covered | pass | 2 |
| Only an edit asks for the earlier result | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 2 |
| One system failed | scripts/test_earlier_rust.py: test_a_doubt[one system failed] | covered | pass | 2 |
| A failure in another run of the commit | scripts/test_earlier_rust.py: test_a_doubt[a failure in another run] | covered | pass | 2 |
| A newer run was cancelled before its decision | scripts/test_earlier_rust.py: test_a_doubt[a newer run was cancelled before its decision] | covered | pass | 2 |
| No run decided yet | scripts/test_earlier_rust.py: test_a_doubt[no run] | covered | pass | 2 |
| GitHub does not answer | scripts/test_earlier_rust.py: test_the_output_of_the_script[GitHub does not answer], test_an_incomplete_list_of_checks | partial | pass | 2 |
| The run that asks does not count | scripts/test_earlier_rust.py: test_a_passed_commit, whose helper ask adds the running job affected of the run that asks | covered | not-run | 2 |

### Not run

- The run that asks does not count: no verification run names whose helper ask adds the running job affected of the run that asks

## Verification runs

- exit 0: `mise run test:scripts` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked` (round 2)
- exit 0: `gh run view 52151224812 --json jobs --jq '[.jobs[] | select(.name == "ci-ok") | .conclusion] == ["failure"]' --exit-status` (round 2)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_passed_commit[each system passed]` (round 2)
- exit 0: `pytest scripts/test_earlier_rust.py::test_the_output_of_the_script[a pass]` (round 2)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_passed_commit[a later run skipped the job]` (round 2)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[one system failed]` (round 2)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[a failure in another run]` (round 2)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[a newer run was cancelled before its decision]` (round 2)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[no run]` (round 2)
- exit 0: `pytest scripts/test_earlier_rust.py::test_the_output_of_the_script[GitHub does not answer]` (round 2)
- exit 0: `pytest scripts/test_earlier_rust.py::test_an_incomplete_list_of_checks` (round 2)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_passed_commit` (round 2)
- exit 0: `cargo nextest run --locked -p mu-cli --test repo_config each_commit_on_main_keeps_its_run` (round 2)
- exit 0: `cargo nextest run --locked -p mu-cli --test repo_config ci_skips_rust_by_the_decision_only` (round 2)

## Dropped

None.

## Lens notes

- verify: The tests each_commit_on_main_keeps_its_run and ci_skips_rust_by_the_decision_only compare expressions of ci.yml with literals. The rule not-our-code can be read to include them, because it names a configuration file. No finding: ci.yml is the code that this change delivers, a wrong edit of it makes the tests fail, the project context counts configuration as tested, and the answer Q1 of clarify.md allows the edit of these tests.
- verify: test_a_passed_commit has no assert statement. No finding: check_passed raises Refused for a commit that did not pass, so the test fails when the behavior breaks.
- verify: The helper answer in scripts/test_earlier_rust.py lists the oldest check first, so every test still passes if the sort by id in check_passed is removed. A case with the newest check first would protect it.
- verify: The stand-ins for gh ignore the path of the request, so no test notices a request for another commit than HEAD_COMMIT.
- verify: The requirement 'An edit reuses a passed Rust result' taken alone asks for a skip after an older failed run too. The requirement 'A doubt runs the Rust check' and its scenario about another run state the opposite, and the code follows them, as D3 does.
- verify: The read check of task 2.2 holds: build.md says that an edit waits for the run in progress, and that the job runs again unless the commit passed.
- verify: The recorded run 52151224812 proves only the red ci-ok of the second part of task 3.1. The artifacts name no run for the green skip of the first part.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 2 | blocker | in-change | unmet-requirement | ["path","scripts/earlier_rust.py",34] | fixed | 9cdfab79b62aa47fa3ecd86b0755c812d4b56e77 | 2 |  | severity? should-fix 0.66 | An answer of GitHub that is valid JSON without the expected fields stops the script with a KeyError or a TypeError. main catches only Refused, so the step and the job affected fail, and the changed files do not decide. The result is a red ci-ok, never a false green one. |
| R-2 | 2 | 2 | should-fix | in-change | false-test | ["path","scripts/test_earlier_rust.py",140] | fixed | 9cdfab79b62aa47fa3ecd86b0755c812d4b56e77 | 2 |  | scope? beyond-scope 0.84 | The scenario 'GitHub does not answer' says that the check prints the reason, but the test asserts only the exit status and the output file. The test still passes if the print of the reason is removed. |
| R-3 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The run that asks does not count"] | fixed | 9cdfab79b62aa47fa3ecd86b0755c812d4b56e77 | 2 |  |  | covered row 'The run that asks does not count' has no verification run |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A doubt runs the Rust check"] | fixed | 9cdfab79b62aa47fa3ecd86b0755c812d4b56e77 | 2 |  |  | the requirement 'A doubt runs the Rust check' is PARTIAL: Two parts are missing. The code: the requirement says 'the job `affected` SHALL leave the decision to the changed files' after 'an answer that is incomplete or not readable'. For the answer {} with the status 0, the script stops with a KeyError, so the job affected fails and the changed files do not decide (ver-1). The tests: the scenario 'GitHub does not answer' says 'it prints the reason', and no test fails when that print is removed (ver-2). The other scenarios hold and have tests. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .github/workflows/ci.yml | dbe8b470f55171a34a943428f793a2b6fc9efb3e | sha256:3b17c4a47cc37e7d3a1ebe3b67c986f15ab8cb5163e1337bea7d95f6e2e012b1 |
| crates/mu-cli/tests/repo_config.rs | 47fe4e9f889cb6339e0c8dbb8de15d8ec541fa71 | sha256:58e426942db7dc6e893db02f1c58cbd10090bc9fd8d1b9b22c8caaeadcd294fc |
| docs/src/content/docs/contributing/build.md | 886fd004bec9a9b87f45b1157341098698949ca1 | sha256:488c904bcb67608ffb89e9167a82199ad851553ab742fdda4d97c1cefb729a2c |
| mise.toml | a094c7b4f474e03929b65c0135ef245c9df07b4a | sha256:e320644c81221fbf5ef3d7cab5d83125e7e3fad9a42b05df1de048b1f096d8a0 |
| openspec/changes/ci-reuse-rust-result/.openspec.yaml | 8639a165a2224b8046d8ce341e6317545d62e415 |  |
| openspec/changes/ci-reuse-rust-result/clarify.md | 47507ad5f315ac264fab8dca2671c844b287efd5 |  |
| openspec/changes/ci-reuse-rust-result/design.md | dab520992c98a9944c1be6eb58798e2232c27d51 |  |
| openspec/changes/ci-reuse-rust-result/explore.md | 8a3f69c181b6bf2c1ace842bdc8e21cf661e53dc |  |
| openspec/changes/ci-reuse-rust-result/proposal.md | ab08a046e5c0d64a931df39512c269302baec2c4 |  |
| openspec/changes/ci-reuse-rust-result/specs/developer-workflow/spec.md | 0a2141a464f31ad4de6065e9efeb51fffe806396 |  |
| openspec/changes/ci-reuse-rust-result/tasks.md | sha256:34130bac67264ac933e3eb8ba780448518be2470abf4e7400c619465a20d1600 |  |
| openspec/review.json | absent |  |
| scripts/earlier_rust.py | d0fedebd9edc833b76941553687603e9b8c7063d | sha256:47149973da51e4ea7563f8c1017f62017ace24821dec22ef627ba2e680006816 |
| scripts/test_earlier_rust.py | 8319040bfd701c2d79b12a1922b418b8faab6851 | sha256:db03f18f242d7491c15027fb991508fdbdc9a366e2a5ee6cb044ac395c4a2a62 |

## Plan review (2026-12-27)

Verdict approve at head af02e61e592ae0e01264ce269bf3edbf8a927dab.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
