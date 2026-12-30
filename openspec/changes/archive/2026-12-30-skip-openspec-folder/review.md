---
verdict: approve
phase: implementation
reviewed_at: 2026-12-30T14:29:49+00:00
head: 99f6c43f48422ed8fe153a04af80685582490716
round: 2
next_id: 20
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
| 1 | plan | pass | 00570476dfcb4ed27aab766b6e5069edbdd06b74 | 399ce124dc446757e9eb6e4da9333b8f6668b5b27e0125117e740f81e28f74e4 | 3f68b674de2e | approve-with-notes | 2 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 99f6c43f48422ed8fe153a04af80685582490716 | fbc3fd23c9928256820448a8e153bdd9428ed46e6df0578c50347b821a98f419 | 3f68b674de2e | approve | 0 | 0 | 0 | 2 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One list of paths has no exceptions | MET | hk.pkl:7 — "local skippedPaths = List("openspec/**", "architecture/**", "docs/**", ".changes/**", "**/*.md")"; .github/workflows/ci.yml:79 — "- '!openspec/**'"; .github/workflows/ci.yml:137 — "!openspec/**"; crates/mu-cli/tests/repo_config.rs:1105 — "assert_eq!(hk_paths(&hk_pkl, "skippedPaths"), Some(skipped.to_vec()));"; crates/mu-cli/tests/repo_config.rs:1107 — "assert_eq!(gaps, Vec::<&str>::new());" |  | 2 |
| CI skips the Rust job for a change of only skipped paths | MET | .github/workflows/ci.yml:34 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; .github/workflows/ci.yml:79 — "- '!openspec/**'"; .github/workflows/ci.yml:110 — "if: needs.affected.outputs.rust != 'false'"; .github/workflows/ci.yml:217 — "allowed-skips: commits${{ needs.affected.outputs.rust == 'false' && ', rust' \|\| '' }}"; crates/mu-cli/tests/repo_config.rs:1105 — "assert_eq!(hk_paths(&hk_pkl, "skippedPaths"), Some(skipped.to_vec()));"; crates/mu-cli/tests/repo_config.rs:1113 — "assert_eq!(gaps, Vec::<&str>::new());"; crates/mu-cli/tests/repo_config.rs:1155 — "assert_eq!(aggregate_gaps(&ci), none);"; scripts/test_merged_base.py:46 — "assert output_of(head, tmp_path, monkeypatch) == f"base={base}\\n""; scripts/test_merged_base.py:90 — "assert output_of(head, tmp_path, monkeypatch) == "base=\\n"" |  | 2 |
| The push hook skips the Rust check for a push of only skipped paths | MET | hk.pkl:7 — "local skippedPaths = List("openspec/**", "architecture/**", "docs/**", ".changes/**", "**/*.md")"; hk.pkl:87 — ""hook_stdin matches '\\\\n.' or not exec_ok('\\(pushDiff) . \\(pathspecs("exclude,glob", skippedPaths))')""; crates/mu-cli/tests/repo_config.rs:1037 — "assert_eq!(hook_gaps(&repo_file("hk.pkl")), none);"; crates/mu-cli/tests/repo_config.rs:1105 — "assert_eq!(hk_paths(&hk_pkl, "skippedPaths"), Some(skipped.to_vec()));" |  | 2 |
| A pull request runs the Rust check on macOS only where the platform can matter | MET | scripts/rust_systems.py:29 — "KNOWN_FOLDERS = ("crates/", "spikes/", ".agents/")"; scripts/rust_systems.py:62 — "if not name.startswith(KNOWN_FOLDERS):"; .github/workflows/ci.yml:125 — "${{ fromJSON(needs.affected.outputs.macos == 'false'"; scripts/test_rust_systems.py:158 — ""openspec/config.yaml","; scripts/test_rust_systems.py:165 — "assert path in reason"; scripts/test_rust_systems.py:80 — "assert ask({path: text})[0] == "macos=false\\n""; scripts/test_rust_systems.py:218 — "assert reason in printed"; crates/mu-cli/tests/repo_config.rs:437 — "if job["strategy"]["matrix"] != serde_json::json!({"os": RUST_SYSTEMS}) {" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The copies of the list are equal | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 2 |
| The decision is to run unless the answer is no | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 2 |
| A push to main gets the same decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 2 |
| A pull request is compared with the commit that it merges into | scripts/test_merged_base.py: test_the_test_merge_names_its_first_parent | covered | pass | 2 |
| A commit of another shape keeps the recorded base | scripts/test_merged_base.py: test_another_shape_of_the_commit_names_no_base | covered | pass | 2 |
| A change of the base branch keeps the recorded base | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 2 |
| The job rust follows the decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 2 |
| A change of only the OpenSpec configuration | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | partial | pass | 2 |
| The condition asks git for the pushed changes | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 2 |
| A push of two refs | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 2 |
| A forced push that drops a commit | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 2 |
| A push of only the OpenSpec configuration | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | partial | pass | 2 |
| Rust files with no platform condition | scripts/test_rust_systems.py: test_a_file_that_cannot_differ_needs_no_macos | covered | pass | 2 |
| A Rust file with a platform condition | scripts/test_rust_systems.py: test_a_platform_condition_needs_macos | covered | pass | 2 |
| A platform condition that the pull request removes | scripts/test_rust_systems.py: test_a_removed_condition_needs_macos | covered | pass | 2 |
| A build file | scripts/test_rust_systems.py: test_a_build_file_needs_macos | covered | pass | 2 |
| A file outside the known folders | scripts/test_rust_systems.py: test_a_build_file_needs_macos | covered | pass | 2 |
| An uncertain answer | scripts/test_rust_systems.py: test_a_doubt_needs_macos | covered | pass | 2 |
| The job rust follows the decision about the systems | crates/mu-cli/tests/repo_config.rs: ci_runs_the_build_task | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked` (round 2)
- exit 0: `mise run test:scripts` (round 2)
- exit 0: `mise run docs:check` (round 2)
- exit 0: `mise run check && mise run hooks:check` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_runs_the_build_task)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_skips_rust_by_the_decision_only)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=hooks_call_the_tasks)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=one_path_list_decides_the_skip)'` (round 2)
- exit 0: `mise exec -- pytest scripts/test_merged_base.py::test_another_shape_of_the_commit_names_no_base` (round 2)
- exit 0: `mise exec -- pytest scripts/test_merged_base.py::test_the_test_merge_names_its_first_parent` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_build_file_needs_macos` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_doubt_needs_macos` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_file_that_cannot_differ_needs_no_macos` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_platform_condition_needs_macos` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_removed_condition_needs_macos` (round 2)

## Dropped

None.

## Lens notes

- verify: D3 of design.md says that the entry goes "with its case in scripts/test_rust_systems.py". The case openspec/config.yaml moved to test_a_build_file_needs_macos, as task 1.2 asks, and it proves the last sentence of D3. The words of D3 can read as a deletion of the case.
- verify: one_path_list_decides_the_skip reads only configuration files of the project. It is not reported as not-our-code: it compares three copies of a list that the project owns, and a change to any one of them makes it fail.
- verify: The read check of task 1.3 holds: build.md lists openspec/ under the paths for which CI skips the job rust and the push hook skips mise run check.
- verify: The defects of R-1 and R-2 are gone: tasks.md has no post-merge task, and the test case fails if openspec/ stays in KNOWN_FOLDERS.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["tasks.md","Post-merge"],"Verify with `git show origin/main:.github/workflows/ci.yml \| rg -c '!openspec/\\\\*\\\\*'`."] | resolved | resolved in round 2 from fixed 7c6c9bdb9db1b681023906bae761af48fcad5682 | 1 |  |  | The post-merge proof of the scenario 'A change of only the OpenSpec configuration' only searches the workflow text, and its command passes with the pattern in one of the two places. It observes no skip. |
| R-2 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","D3: `openspec/` leaves the known folders of `rust_systems.py`"],"If such a path reaches the script, the answer is that macOS is needed, which is the safe answer."] | resolved | resolved in round 2 from fixed 7c6c9bdb9db1b681023906bae761af48fcad5682 | 1 |  |  | D3 says that a path under openspec/ that reaches rust_systems.py answers that macOS is needed, but task 1.2 only deletes the test case. The verification of the task also passes if the entry stays in KNOWN_FOLDERS. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .github/workflows/ci.yml | 333355b7ce5f7497587931047e8ee12de76da1d7 | sha256:e575a8a20436b80becbcd29103ce269afb3f118ccb878ad3ceee5ebea921467f |
| crates/mu-cli/tests/repo_config.rs | c6bdfbc3c664f9159a3e58bad4e026c7f2f825d4 | sha256:5e715eae8d0c35052d8513a8031563fb520b38a1bca16603019918dcaa6ac2ab |
| docs/src/content/docs/contributing/build.md | 7d0824fd8e441c0b37f60f895043308e702031da | sha256:503f39631cc19a3ea1469d27cc28c64a335fd25f824aee1205b43d2cbbd3e145 |
| hk.pkl | abd9cd53c4d8dfe82d228628dec2f1ec5c58b8d1 | sha256:de9b2c237addd3992b0ff041d561c7b2943a2244163b6e4d5219a50645685a27 |
| openspec/changes/skip-openspec-folder/.openspec.yaml | 489be8414a38fe41c0f044fbcd410ce73d1fedd3 |  |
| openspec/changes/skip-openspec-folder/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/skip-openspec-folder/design.md | 898d33a997743e0b5342da5fb590c58fdb20fd7f |  |
| openspec/changes/skip-openspec-folder/explore.md | 32bc879f49d5e2893187193973a169626eab0d7b |  |
| openspec/changes/skip-openspec-folder/proposal.md | 55ec5a8a17c609c480d3f963fa30aee891cac8c7 |  |
| openspec/changes/skip-openspec-folder/specs/developer-workflow/spec.md | 03ba6832fce76f261af85a1ac91bd284f9a71fc3 |  |
| openspec/changes/skip-openspec-folder/tasks.md | sha256:9ddc2cc795c6f6760c2b1dfc9f60a99d57ea43075ca49903cb422b72a827440e |  |
| openspec/review.json | absent |  |
| scripts/rust_systems.py | 3afc8a38e0103a5c163ee00826275f654c96132a | sha256:38f8d794b105b96a6a09b96fab8cc5e8c4eff6c0524212ae5a72e12a48e1f41e |
| scripts/test_rust_systems.py | fbc56d9049d980d7c3c4ba90ee308d0ae267e949 | sha256:af1b9924f8310239ea2db230003fea63a1806c1f9cfed56b3b3e3356d89a80ed |

## Plan review (2026-12-30)

Verdict approve-with-notes at head 00570476dfcb4ed27aab766b6e5069edbdd06b74.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | in-change | The post-merge proof of the scenario 'A change of only the OpenSpec configuration' only searches the workflow text, and its command passes with the pattern in one of the two places. It observes no skip. | tasks.md > Post-merge — "Verify with `git show origin/main:.github/workflows/ci.yml \| rg -c '!openspec/\\*\\*'`." | Either make 3.1 read the job results of a CI run whose only changed files outside the old skipped paths are under openspec/, such as openspec/config.yaml: affected passed, rust skipped, ci-ok passed. Or remove 3.1: task 1.1 already compares both places, and D4 leaves the rest to review. If the text search stays, it must ask for exactly 2 matches, because rg -c exits 0 for 1. |  |  | false-test |
| R-2 | plan-edges | should-fix | in-change | D3 says that a path under openspec/ that reaches rust_systems.py answers that macOS is needed, but task 1.2 only deletes the test case. The verification of the task also passes if the entry stays in KNOWN_FOLDERS. | design.md > D3: `openspec/` leaves the known folders of `rust_systems.py` — "If such a path reaches the script, the answer is that macOS is needed, which is the safe answer." | In task 1.2, move the case "openspec/config.yaml" from test_a_file_that_cannot_differ_needs_no_macos to test_a_build_file_needs_macos instead of deleting it, and see it fail before the entry goes. |  |  | false-test |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
