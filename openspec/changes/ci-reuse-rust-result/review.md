---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-27T18:58:41+00:00
head: e1b0deee71f36660f69731fa1ccdfe2d405d7b8d
round: 3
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | af02e61e592ae0e01264ce269bf3edbf8a927dab | e58d364a43daa40e075eb8be2b6881382be7b96e7efeba4dfcfa781b5996931e | c09990c2f5e8 | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | e6379a5d15b192a580036d04b24809c1081f8744 | caf3e7200830a7cb0134abbd976979e7096a69473a73106b6ddc7e6b07f9339f | c09990c2f5e8 | changes-requested | 4 | 0 | 0 | 0 |  |
| 3 | implementation | pass | e1b0deee71f36660f69731fa1ccdfe2d405d7b8d | e2d5f24c87317028ded2dc576222ef6994fc39761b7f84863da0bb051ccede73 | 1c0edd24e19f | approve | 0 | 0 | 0 | 4 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An edit of a pull request keeps the run in progress | MET | .github/workflows/ci.yml:19 — "cancel-in-progress: ${{ github.event.action != 'edited' \|\| github.event.changes.base != null }}"; crates/mu-cli/tests/repo_config.rs:1355 — "serde_json::json!({"group": CI_GROUP, "cancel-in-progress": CI_CANCEL})" |  | 3 |
| An edit reuses a passed Rust result | MET | .github/workflows/ci.yml:33 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; .github/workflows/ci.yml:65 — "if: github.event.action == 'edited' && !github.event.changes.base"; scripts/earlier_rust.py:65 — "if run["conclusion"] != "success":"; scripts/test_earlier_rust.py:185 — "pytest.param(PASS, 0, "1", "passed=true", "already passed", id="a pass"),"; scripts/test_earlier_rust.py:83 — "pytest.param([PASSED, SKIPPED], id="a later run skipped the job"),"; crates/mu-cli/tests/repo_config.rs:590 — "\|\| step["if"] != EARLIER_CONDITION" |  | 3 |
| A doubt runs the Rust check | MET | scripts/earlier_rust.py:69 — "if run["conclusion"] in FAILED:"; scripts/earlier_rust.py:71 — "if run["id"] > oldest_pass and run["conclusion"] not in {"success", "skipped"}:"; scripts/earlier_rust.py:87 — "and run["conclusion"] not in {None, "success", "failure"}"; scripts/earlier_rust.py:105 — "except (AttributeError, KeyError, TypeError, ValueError) as error:"; scripts/test_earlier_rust.py:160 — "assert reason in str(refused.value)"; scripts/test_earlier_rust.py:173 — "with pytest.raises(Refused, match="did not list each item"):"; scripts/test_earlier_rust.py:235 — "assert message in script.stderr" |  | 3 |
| Each commit on main keeps its own check | MET | .github/workflows/ci.yml:18 — "group: ci-${{ github.event_name == 'push' && github.sha \|\| github.ref }}"; crates/mu-cli/tests/repo_config.rs:1355 — "serde_json::json!({"group": CI_GROUP, "cancel-in-progress": CI_CANCEL})" |  | 3 |
| CI skips the Rust job for a change of only skipped paths | MET | .github/workflows/ci.yml:33 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; .github/workflows/ci.yml:75 — "if: needs.affected.outputs.rust != 'false'"; crates/mu-cli/tests/repo_config.rs:561 — "if job["outputs"]["rust"] != RUST_DECISION {"; crates/mu-cli/tests/repo_config.rs:1346 — "let gaps = decision_gaps(&repo_file(".github/workflows/ci.yml"));" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The workflow states when it cancels | crates/mu-cli/tests/repo_config.rs: each_commit_on_main_keeps_its_run | covered | pass | 3 |
| Each system passed | scripts/test_earlier_rust.py: test_the_output_of_the_script[a pass] | covered | pass | 3 |
| A later run skipped the job | scripts/test_earlier_rust.py: test_a_passed_commit[a later run skipped the job] | covered | pass | 3 |
| Only an edit asks for the earlier result | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |
| One system failed | scripts/test_earlier_rust.py: test_a_doubt[one system failed] | covered | pass | 3 |
| A failure in another run of the commit | scripts/test_earlier_rust.py: test_a_doubt[a failure in another run] | covered | pass | 3 |
| A newer run was cancelled before its decision | scripts/test_earlier_rust.py: test_a_doubt[a newer run was cancelled before its decision] | covered | pass | 3 |
| A newer run was cancelled while it waited | scripts/test_earlier_rust.py: test_a_doubt[a newer run was cancelled while it waited] | covered | pass | 3 |
| A person runs the run again | scripts/test_earlier_rust.py: test_the_output_of_the_script[a run again] | covered | pass | 3 |
| No run decided yet | scripts/test_earlier_rust.py: test_a_doubt[no run] | covered | pass | 3 |
| GitHub does not answer | scripts/test_earlier_rust.py: test_the_output_of_the_script[GitHub does not answer] | covered | pass | 3 |
| The run that asks does not count | scripts/test_earlier_rust.py: test_a_passed_commit[each system passed] | covered | pass | 3 |
| The run of a push has a group of its own | crates/mu-cli/tests/repo_config.rs: each_commit_on_main_keeps_its_run | covered | pass | 3 |
| The decision is to run unless the answer is no | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |
| A push to main gets the same decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |
| The job rust follows the decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `mise run test:scripts` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked` (round 3)
- exit 0: `gh run view 52151224812 --json jobs --jq '[.jobs[] | select(.name == "ci-ok") | .conclusion] == ["failure"]' --exit-status` (round 3)
- exit 0: `cargo nextest run --locked -p mu-cli --test repo_config ci_skips_rust_by_the_decision_only` (round 3)
- exit 0: `cargo nextest run --locked -p mu-cli --test repo_config each_commit_on_main_keeps_its_run` (round 3)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[a failure in another run]` (round 3)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[a newer run was cancelled before its decision]` (round 3)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[a newer run was cancelled while it waited]` (round 3)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[no run]` (round 3)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[one system failed]` (round 3)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_passed_commit[a later run skipped the job]` (round 3)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_passed_commit[each system passed]` (round 3)
- exit 0: `pytest scripts/test_earlier_rust.py::test_the_output_of_the_script[GitHub does not answer]` (round 3)
- exit 0: `pytest scripts/test_earlier_rust.py::test_the_output_of_the_script[a pass]` (round 3)
- exit 0: `pytest scripts/test_earlier_rust.py::test_the_output_of_the_script[a run again]` (round 3)

## Dropped

None.

## Lens notes

- verify: R-1, R-2 and R-4 are gone at head: main catches an answer without the expected fields, and test_the_output_of_the_script asserts the printed reason for each doubt it runs.
- verify: The rules in repo_config.rs compare the text of ci.yml with constants. This is not reported as not-our-code: the answer to Q1 in clarify.md keeps these rules as tests, and openspec/config.yaml counts the configuration as something that the project tests.
- verify: test_a_passed_commit has no assert statement. This is not reported as no-assertion: check_passed answers a pass by raising nothing, so a wrong refusal fails the test, and the case 'a pass' asserts passed=true through the whole script.
- verify: unlisted-edge: a person runs an older run again and cancels it while it waits, after a newer run passed. The script compares the ids of the runs, so it does not see that cancelled attempt. The spec names only a newer run.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 3 | blocker | in-change | unmet-requirement | ["path","scripts/earlier_rust.py",34] | resolved | resolved in round 3 from fixed 9cdfab79b62aa47fa3ecd86b0755c812d4b56e77 | 2 |  | severity? should-fix 0.66 | An answer of GitHub that is valid JSON without the expected fields stops the script with a KeyError or a TypeError. main catches only Refused, so the step and the job affected fail, and the changed files do not decide. The result is a red ci-ok, never a false green one. |
| R-2 | 2 | 3 | should-fix | in-change | false-test | ["path","scripts/test_earlier_rust.py",140] | resolved | resolved in round 3 from fixed 9cdfab79b62aa47fa3ecd86b0755c812d4b56e77 | 2 |  | scope? beyond-scope 0.84 | The scenario 'GitHub does not answer' says that the check prints the reason, but the test asserts only the exit status and the output file. The test still passes if the print of the reason is removed. |
| R-3 | 2 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The run that asks does not count"] | resolved | resolved in round 3 from fixed 9cdfab79b62aa47fa3ecd86b0755c812d4b56e77 | 2 |  |  | covered row 'The run that asks does not count' has no verification run |
| R-4 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A doubt runs the Rust check"] | resolved | resolved in round 3 from fixed 9cdfab79b62aa47fa3ecd86b0755c812d4b56e77 | 2 |  |  | the requirement 'A doubt runs the Rust check' is PARTIAL: Two parts are missing. The code: the requirement says 'the job `affected` SHALL leave the decision to the changed files' after 'an answer that is incomplete or not readable'. For the answer {} with the status 0, the script stops with a KeyError, so the job affected fails and the changed files do not decide (ver-1). The tests: the scenario 'GitHub does not answer' says 'it prints the reason', and no test fails when that print is removed (ver-2). The other scenarios hold and have tests. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .github/workflows/ci.yml | 6ddf328e10f6cdd21e98254fa95feb7ee94296c9 | sha256:25bfcd2abaaf1aee996f88d4a285fed76d839de32f009ed2c0ce63255c9694b9 |
| crates/mu-cli/tests/repo_config.rs | 47fe4e9f889cb6339e0c8dbb8de15d8ec541fa71 | sha256:58e426942db7dc6e893db02f1c58cbd10090bc9fd8d1b9b22c8caaeadcd294fc |
| docs/src/content/docs/contributing/build.md | 706fd76ea88e65d821389f432737056607eb0f72 | sha256:74bfc0a3e9d700aa77962e7f307da1de4fee818af20b1aec3e7605f8121543e1 |
| mise.toml | a094c7b4f474e03929b65c0135ef245c9df07b4a | sha256:e320644c81221fbf5ef3d7cab5d83125e7e3fad9a42b05df1de048b1f096d8a0 |
| openspec/changes/ci-reuse-rust-result/.openspec.yaml | 8639a165a2224b8046d8ce341e6317545d62e415 |  |
| openspec/changes/ci-reuse-rust-result/clarify.md | 47507ad5f315ac264fab8dca2671c844b287efd5 |  |
| openspec/changes/ci-reuse-rust-result/design.md | e348ab5d727dc2be7dd307f5e66bcc8f5bc36940 |  |
| openspec/changes/ci-reuse-rust-result/explore.md | 8a3f69c181b6bf2c1ace842bdc8e21cf661e53dc |  |
| openspec/changes/ci-reuse-rust-result/proposal.md | 6a97928f836e495186e6e718241d909203947a42 |  |
| openspec/changes/ci-reuse-rust-result/specs/developer-workflow/spec.md | 182375fcc3a7b0e14ec508c98a1fd140084159e1 |  |
| openspec/changes/ci-reuse-rust-result/tasks.md | sha256:34130bac67264ac933e3eb8ba780448518be2470abf4e7400c619465a20d1600 |  |
| openspec/review.json | absent |  |
| scripts/earlier_rust.py | 4d9b889351aaee79a775a1cbb0e63ff34467bbf6 | sha256:999dcdbfc7c45d02f844985fdb0ada22e703b4c1c761034e92296f0cd318472e |
| scripts/rust_check.py | d1931c8f6826de724f37e610ad730cbba264fda2 | sha256:0ef9225de77ccfd4d85a01afa14f484aedb65893606fa48acaea7787b8d21333 |
| scripts/test_earlier_rust.py | 49fbb6e851e0d15ea57b28a14b8b5736975ce56f | sha256:65d46d4b3724424d3f813ec49ac029b0becef54c5701b28098010dfb1ad1d95e |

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
