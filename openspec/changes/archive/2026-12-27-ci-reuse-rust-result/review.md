---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-27T20:34:43+00:00
head: 154acded0d37ccdb79e7524bc6e70c914b74d7d9
round: 4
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
| 4 | implementation | pass | 154acded0d37ccdb79e7524bc6e70c914b74d7d9 | d5183b6a9e5a4512a9f5b518bf541d177c7db462c2e377b8038af0bb6b3c69ec | 1c0edd24e19f | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An edit of a pull request keeps the run in progress | MET | .github/workflows/ci.yml:19 — "cancel-in-progress: ${{ github.event.action != 'edited' \|\| github.event.changes.base != null }}"; crates/mu-cli/tests/repo_config.rs:1355 — "serde_json::json!({"group": CI_GROUP, "cancel-in-progress": CI_CANCEL})" |  | 4 |
| An edit reuses a passed Rust result | MET | .github/workflows/ci.yml:33 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; .github/workflows/ci.yml:65 — "if: github.event.action == 'edited' && !github.event.changes.base"; scripts/earlier_rust.py:111 — "passed = "true""; scripts/test_earlier_rust.py:83 — "pytest.param([PASSED, SKIPPED], id="a later run skipped the job"),"; scripts/test_earlier_rust.py:185 — "pytest.param(PASS, 0, "1", "passed=true", "already passed", id="a pass"),"; crates/mu-cli/tests/repo_config.rs:590 — "\|\| step["if"] != EARLIER_CONDITION" |  | 4 |
| A doubt runs the Rust check | MET | scripts/earlier_rust.py:69 — "if run["conclusion"] in FAILED:"; scripts/earlier_rust.py:71 — "if run["id"] > oldest_pass and run["conclusion"] not in {"success", "skipped"}:"; scripts/earlier_rust.py:87 — "and run["conclusion"] not in {None, "success", "failure"}"; scripts/earlier_rust.py:105 — "except (AttributeError, KeyError, TypeError, ValueError) as error:"; scripts/test_earlier_rust.py:160 — "assert reason in str(refused.value)"; scripts/test_earlier_rust.py:173 — "with pytest.raises(Refused, match="did not list each item"):"; scripts/test_earlier_rust.py:235 — "assert message in script.stderr" |  | 4 |
| Each commit on main keeps its own check | MET | .github/workflows/ci.yml:18 — "group: ci-${{ github.event_name == 'push' && github.sha \|\| github.ref }}"; crates/mu-cli/tests/repo_config.rs:1355 — "serde_json::json!({"group": CI_GROUP, "cancel-in-progress": CI_CANCEL})" |  | 4 |
| CI skips the Rust job for a change of only skipped paths | MET | .github/workflows/ci.yml:33 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; .github/workflows/ci.yml:75 — "if: needs.affected.outputs.rust != 'false'"; crates/mu-cli/tests/repo_config.rs:561 — "if job["outputs"]["rust"] != RUST_DECISION {"; crates/mu-cli/tests/repo_config.rs:1347 — "assert_eq!(gaps, Vec::<&str>::new());" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The workflow states when it cancels | crates/mu-cli/tests/repo_config.rs: each_commit_on_main_keeps_its_run | covered | pass | 4 |
| Each system passed | scripts/test_earlier_rust.py: test_a_passed_commit[each system passed] | covered | pass | 4 |
| A later run skipped the job | scripts/test_earlier_rust.py: test_a_passed_commit[a later run skipped the job] | covered | pass | 4 |
| Only an edit asks for the earlier result | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 4 |
| One system failed | scripts/test_earlier_rust.py: test_a_doubt[one system failed] | covered | pass | 4 |
| A failure in another run of the commit | scripts/test_earlier_rust.py: test_a_doubt[a failure in another run] | covered | pass | 4 |
| A newer run was cancelled before its decision | scripts/test_earlier_rust.py: test_a_doubt[a newer run was cancelled before its decision] | covered | pass | 4 |
| A newer run was cancelled while it waited | scripts/test_earlier_rust.py: test_a_doubt[a newer run was cancelled while it waited] | covered | pass | 4 |
| A person runs the run again | scripts/test_earlier_rust.py: test_the_output_of_the_script[a run again] | covered | pass | 4 |
| No run decided yet | scripts/test_earlier_rust.py: test_a_doubt[no run] | covered | pass | 4 |
| GitHub does not answer | scripts/test_earlier_rust.py: test_the_output_of_the_script[GitHub does not answer] | covered | pass | 4 |
| The run that asks does not count | scripts/test_earlier_rust.py: test_a_passed_commit[each system passed] | covered | pass | 4 |
| The run of a push has a group of its own | crates/mu-cli/tests/repo_config.rs: each_commit_on_main_keeps_its_run | covered | pass | 4 |
| The decision is to run unless the answer is no | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 4 |
| A push to main gets the same decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 4 |
| The job rust follows the decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `mise run test:scripts` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked` (round 4)
- exit 0: `gh run view 52151224812 --json jobs --jq '[.jobs[] | select(.name == "ci-ok") | .conclusion] == ["failure"]' --exit-status` (round 4)
- exit 0: `cargo nextest run --locked -p mu-cli --test repo_config ci_skips_rust_by_the_decision_only` (round 4)
- exit 0: `cargo nextest run --locked -p mu-cli --test repo_config each_commit_on_main_keeps_its_run` (round 4)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[a failure in another run]` (round 4)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[a newer run was cancelled before its decision]` (round 4)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[a newer run was cancelled while it waited]` (round 4)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[no run]` (round 4)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_doubt[one system failed]` (round 4)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_passed_commit[a later run skipped the job]` (round 4)
- exit 0: `pytest scripts/test_earlier_rust.py::test_a_passed_commit[each system passed]` (round 4)
- exit 0: `pytest scripts/test_earlier_rust.py::test_the_output_of_the_script[GitHub does not answer]` (round 4)
- exit 0: `pytest scripts/test_earlier_rust.py::test_the_output_of_the_script[a run again]` (round 4)

## Dropped

None.

## Lens notes

- verify: The read check of task 2.2 holds. Line 189 of build.md says that an edit does not cancel a run in progress but waits for it, and that it skips rust only after a pass. In a doubt the changed files decide, so an edit of a pull request with only skipped paths does not run rust. The page is more exact than the statement of the task.
- verify: The script also refuses when the job affected itself failed in an older run and a newer run passed. The delta spec names a missing result and a failed Rust check, not this case. D3 of design.md states the rule for each check run named affected, and the effect is one more Rust run, never a hidden failure. So it lowers no grade.
- verify: The tests of ci.yml in repo_config.rs compare expressions of the workflow with constants. They are not graded as not-our-code: the workflow is the code that this change delivers, an edit of it makes them fail, and the scenarios state what the workflow file holds.
- verify: An edit of a pull request whose head is a commit of main can leave that commit with both a passed and a skipped Rust result. ran_rust in scripts/rust_check.py refuses that mix, so the release gate blocks and never passes falsely. A change of only skipped paths could already cause the mix before this change.
- verify: The defects of R-1, R-2 and R-4 are gone at head: main catches an unreadable answer, and test_the_output_of_the_script asserts the printed reason. The run of mise run test:scripts covers the scenario of R-3.
- verify: No new or changed test relies on a wait.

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
| docs/src/content/docs/contributing/build.md | 24f3d7d43eb09ac677f1c46a2fe1734b4c8e5d05 | sha256:f48ca65795e27a5ec7a62835b63b42eeda4d05ee73bc9b92aaf3bbfefa5d558c |
| mise.toml | a094c7b4f474e03929b65c0135ef245c9df07b4a | sha256:e320644c81221fbf5ef3d7cab5d83125e7e3fad9a42b05df1de048b1f096d8a0 |
| openspec/changes/ci-reuse-rust-result/.openspec.yaml | 8639a165a2224b8046d8ce341e6317545d62e415 |  |
| openspec/changes/ci-reuse-rust-result/clarify.md | 47507ad5f315ac264fab8dca2671c844b287efd5 |  |
| openspec/changes/ci-reuse-rust-result/design.md | b0a31a73088cf76e822d5b2e42e57df5b95384ff |  |
| openspec/changes/ci-reuse-rust-result/explore.md | 8a3f69c181b6bf2c1ace842bdc8e21cf661e53dc |  |
| openspec/changes/ci-reuse-rust-result/proposal.md | 5a411b4d2bfb0a87f5f6a59e5fbcb6db90085587 |  |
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
