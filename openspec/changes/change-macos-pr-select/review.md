---
verdict: approve
phase: implementation
reviewed_at: 2026-12-30T03:55:06+00:00
head: cfefb35c2b51d0cb605a06255a4b08860f696081
round: 2
next_id: 16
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
| 1 | plan | pass | 861e445260fd6c274dcd6ec8994725e21487c6ac | e14ae636293c17490f37eb4d9ca3229cda76fde48f9f78794ad5a943df1f99da | 393f2bab3976 | approve-with-notes | 15 | 0 | 0 | 0 |  |
| 2 | implementation | pass | cfefb35c2b51d0cb605a06255a4b08860f696081 | 4d2d402731332d48247c765ebd2696e15061f8a8e7ef1a2a986fb71d171627da | db6aad76fb50 | approve | 0 | 0 | 0 | 15 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A pull request runs the Rust check on macOS only where the platform can matter | MET | scripts/rust_systems.py:97 — "conditions = files_with_condition("HEAD") \| files_with_condition(base)"; scripts/rust_systems.py:92 — "if is_build_file(name):"; .github/workflows/ci.yml:37 — "macos: ${{ steps.systems.outputs.macos != 'false' \|\| steps.earlier.outputs.passed == 'false' }}"; .github/workflows/ci.yml:126 — "${{ fromJSON(needs.affected.outputs.macos == 'false'"; scripts/test_rust_systems.py:105 — "assert output == "macos=true\\n""; scripts/test_rust_systems.py:81 — "assert ask({path: text})[0] == "macos=false\\n""; scripts/test_rust_systems.py:209 — "assert reason in printed"; crates/mu-cli/tests/repo_config.rs:437 — "if job["strategy"]["matrix"] != serde_json::json!({"os": RUST_SYSTEMS}) {" |  | 2 |
| A pull request can ask for the macOS check | MET | scripts/rust_systems.py:88 — "if REQUEST.search(body):"; .github/workflows/ci.yml:93 — "PR_BODY: ${{ github.event.pull_request.body }}"; scripts/test_rust_systems.py:176 — "assert "description" in reason"; scripts/test_rust_systems.py:190 — "assert ask({RUST: PLAIN}, body=body)[0] == "macos=false\\n"" |  | 2 |
| One task builds mu for use | MET | mise.toml:45 — "cargo build -p mu-cli --locked --target-dir "${CARGO_TARGET_DIR:-target}""; .github/workflows/ci.yml:149 — "- run: mise run build"; crates/mu-cli/tests/repo_config.rs:1014 — "assert_eq!(build_job_gaps(&repo_file(".github/workflows/ci.yml")), none);"; crates/mu-cli/tests/build_task.rs:158 — "assert_eq!(workspace.placed(), "old", "{tool} {script}");"; crates/mu-cli/tests/build_task.rs:212 — "assert!(stderr(&output).contains("target/local/mu is up to date"));" |  | 2 |
| An edit reuses a passed Rust result | MET | scripts/earlier_rust.py:69 — "if needs_macos and MACOS_JOB not in systems:"; .github/workflows/ci.yml:34 — "rust: ${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}"; scripts/test_earlier_rust.py:108 — "ask(monkeypatch, LINUX, macos=False)"; scripts/test_earlier_rust.py:262 — "assert written.read_text() == f"{output}\\n""; crates/mu-cli/tests/repo_config.rs:636 — "\|\| step["if"] != EARLIER_CONDITION" |  | 2 |
| A doubt runs the Rust check | MET | scripts/earlier_rust.py:102 — "needs_macos = os.environ["MACOS"] != "false""; scripts/earlier_rust.py:70 — "raise Refused(f"The pull request needs macOS, and the commit {commit} did not run there")"; .github/workflows/ci.yml:37 — "steps.earlier.outputs.passed == 'false' }}"; scripts/test_earlier_rust.py:179 — "assert reason in str(refused.value)"; crates/mu-cli/tests/repo_config.rs:614 — "if job["outputs"]["macos"] != MACOS_DECISION {" |  | 2 |
| A final version needs a passed Rust check | MET | scripts/rust_check.py:125 — "if rust == {"success"}:"; scripts/rust_check.py:126 — "if not any(name == MACOS_JOB for name, _ in results):"; scripts/rust_check.py:129 — "if rust == {"skipped"} and affected == {"success"}:"; mise.toml:316 — "uv run --script scripts/rust_check.py"; scripts/test_rust_check.py:128 — "assert checked_commit(REPO, "c0") == checked"; scripts/test_rust_check.py:136 — "refuses("commit c1 did not pass")"; scripts/test_rust_check.py:141 — "refuses("Rust check of the commit c1 did not run on macOS")"; scripts/test_rust_check.py:155 — "refuses("commit c1 did not pass")"; scripts/test_rust_check.py:290 — "refuses(reason)"; crates/mu-cli/tests/release_tasks.rs:97 — "assert_eq!(tools.calls("uv").len(), 1);" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Rust files with no platform condition | scripts/test_rust_systems.py: test_a_file_that_cannot_differ_needs_no_macos, test_a_near_miss_needs_no_macos | covered | pass | 2 |
| A Rust file with a platform condition | scripts/test_rust_systems.py: test_a_platform_condition_needs_macos | covered | pass | 2 |
| A platform condition that the pull request removes | scripts/test_rust_systems.py: test_a_removed_condition_needs_macos | covered | pass | 2 |
| A build file | scripts/test_rust_systems.py: test_a_build_file_needs_macos | covered | pass | 2 |
| A file outside the known folders | scripts/test_rust_systems.py: test_a_build_file_needs_macos | covered | pass | 2 |
| An uncertain answer | scripts/test_rust_systems.py: test_a_doubt_needs_macos | covered | pass | 2 |
| The job rust follows the decision about the systems | crates/mu-cli/tests/repo_config.rs: ci_runs_the_build_task, ci_skips_rust_by_the_decision_only | covered | pass | 2 |
| The line is there | scripts/test_rust_systems.py: test_the_line_asks_for_macos | covered | pass | 2 |
| The words inside another line | scripts/test_rust_systems.py: test_another_description_asks_for_nothing | covered | pass | 2 |
| The build task builds and places the binary | crates/mu-cli/tests/build_task.rs: build_task_builds_signs_and_places_mu, build_task_places_the_mu_that_cargo_built | covered | pass | 2 |
| A failed step keeps the older file | crates/mu-cli/tests/build_task.rs: build_task_keeps_the_older_mu_after_a_failure | covered | pass | 2 |
| CI runs the build task | crates/mu-cli/tests/repo_config.rs: ci_runs_the_build_task | covered | pass | 2 |
| An unchanged build stays in place | crates/mu-cli/tests/build_task.rs: build_task_leaves_an_unchanged_build | covered | pass | 2 |
| A change places a new build | crates/mu-cli/tests/build_task.rs: build_task_places_a_changed_build | covered | pass | 2 |
| A checksum that fails stops the task | crates/mu-cli/tests/build_task.rs: build_task_stops_on_a_failed_checksum | covered | pass | 2 |
| A failed write of the stamp | crates/mu-cli/tests/build_task.rs: build_task_warns_on_a_failed_stamp | covered | pass | 2 |
| Each system passed | scripts/test_earlier_rust.py: test_a_passed_commit[each system passed], test_the_output_of_the_script[a pass] | covered | pass | 2 |
| Only Linux ran, and macOS is not needed | scripts/test_earlier_rust.py: test_only_linux_ran_and_macos_is_not_needed, test_the_output_of_the_script[no need of macOS] | covered | pass | 2 |
| A later run skipped the job | scripts/test_earlier_rust.py: test_a_passed_commit[a later run skipped the job] | covered | pass | 2 |
| Only an edit asks for the earlier result | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 2 |
| One system failed | scripts/test_earlier_rust.py: test_a_doubt[one system failed] | covered | pass | 2 |
| macOS is needed and did not run | scripts/test_earlier_rust.py: test_a_doubt[macOS is needed and did not run], test_the_output_of_the_script[an empty answer about macOS] | covered | pass | 2 |
| A doubt runs both systems | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only; scripts/test_earlier_rust.py: test_a_bad_macos_job_counts_when_macos_is_not_needed | covered | pass | 2 |
| A failure in another run of the commit | scripts/test_earlier_rust.py: test_a_doubt[a failure in another run] | covered | pass | 2 |
| A newer run was cancelled before its decision | scripts/test_earlier_rust.py: test_a_doubt[a newer run was cancelled before its decision] | covered | pass | 2 |
| A newer run was cancelled while it waited | scripts/test_earlier_rust.py: test_a_doubt[a newer run was cancelled while it waited] | covered | pass | 2 |
| A person runs the run again | scripts/test_earlier_rust.py: test_the_output_of_the_script[a run again] | covered | pass | 2 |
| No run decided yet | scripts/test_earlier_rust.py: test_a_doubt[no run], test_a_doubt[no run started the job] | covered | pass | 2 |
| GitHub does not answer | scripts/test_earlier_rust.py: test_the_output_of_the_script[GitHub does not answer], test_an_incomplete_list | covered | pass | 2 |
| The run that asks does not count | scripts/test_earlier_rust.py: test_a_passed_commit | covered | pass | 2 |
| Only text changed after a checked commit | scripts/test_rust_check.py: test_only_text_after_a_checked_commit | covered | pass | 2 |
| The last commit with a Rust check did not pass | scripts/test_rust_check.py: test_the_last_rust_check_did_not_pass | covered | pass | 2 |
| A Rust check with no macOS job | scripts/test_rust_check.py: test_a_check_with_no_macos_job | covered | pass | 2 |
| A commit with no decision | scripts/test_rust_check.py: test_a_commit_with_no_decision | covered | pass | 2 |
| No answer about the Rust check | scripts/test_rust_check.py: test_no_answer | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `mise run test:scripts` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked` (round 2)
- exit 0: `mise run lint:actions` (round 2)
- exit 0: `mise run docs:check` (round 2)
- exit 0: `mise run check && mise run test:scripts` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_builds_signs_and_places_mu)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_keeps_the_older_mu_after_a_failure)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_leaves_an_unchanged_build)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_a_changed_build)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_the_mu_that_cargo_built)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_stops_on_a_failed_checksum)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_warns_on_a_failed_stamp)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_runs_the_build_task)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_skips_rust_by_the_decision_only)'` (round 2)
- exit 0: `mise exec -- pytest scripts/test_earlier_rust.py::test_a_bad_macos_job_counts_when_macos_is_not_needed` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[a failure in another run]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[a newer run was cancelled before its decision]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[a newer run was cancelled while it waited]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[macOS is needed and did not run]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[no run started the job]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[no run]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_doubt[one system failed]'` (round 2)
- exit 0: `mise exec -- pytest scripts/test_earlier_rust.py::test_a_passed_commit` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_passed_commit[a later run skipped the job]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_a_passed_commit[each system passed]'` (round 2)
- exit 0: `mise exec -- pytest scripts/test_earlier_rust.py::test_an_incomplete_list` (round 2)
- exit 0: `mise exec -- pytest scripts/test_earlier_rust.py::test_only_linux_ran_and_macos_is_not_needed` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_the_output_of_the_script[GitHub does not answer]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_the_output_of_the_script[a pass]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_the_output_of_the_script[a run again]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_the_output_of_the_script[an empty answer about macOS]'` (round 2)
- exit 0: `mise exec -- pytest 'scripts/test_earlier_rust.py::test_the_output_of_the_script[no need of macOS]'` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_a_check_with_no_macos_job` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_a_commit_with_no_decision` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_no_answer` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_only_text_after_a_checked_commit` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_check.py::test_the_last_rust_check_did_not_pass` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_build_file_needs_macos` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_doubt_needs_macos` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_file_that_cannot_differ_needs_no_macos` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_near_miss_needs_no_macos` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_platform_condition_needs_macos` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_a_removed_condition_needs_macos` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_another_description_asks_for_nothing` (round 2)
- exit 0: `mise exec -- pytest scripts/test_rust_systems.py::test_the_line_asks_for_macos` (round 2)

## Dropped

None.

## Lens notes

- verify: unlisted-edge: the request line after the Markdown bullet `+`, or after a number or a task box, is not found, so macOS does not run. The scenario says only `a bullet`. The script takes `-` and `*`, the same marks as lint:change-note, which D4 names as the model, so this is no defect.
- verify: The scenario `A failed step keeps the older file` names a failed copy. The case with a cargo that writes nothing now stops at the first cksum and not at cp, so no case makes cp fail. The change touches neither that script nor that test, and the test fails without the set -eu that gives the behavior.
- verify: ci_runs_the_build_task and ci_skips_rust_by_the_decision_only compare expressions of ci.yml with literals. The scenarios ask what a reader reads in the workflow, which is configuration that the project owns, so they are not graded as not-our-code. They do not show how GitHub evaluates the expressions. The trial pull request of `Workflow follow-up` shows that.
- verify: The read checks of tasks 3.1, 3.2 and 3.3 hold. The comment in the pull request template starts with `<`, so the pattern of the request does not match it.
- verify: No new or changed test relies on a wait.
- verify: The read checks of tasks.md and the requirements of the developer-workflow delta belong to batch 1, so this envelope does not judge them.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: A doubt runs the Rust check"],"a job that runs SHALL run on Linux and on macOS. They do not prove it after a missing result"] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | Read as written, the requirement 'A doubt runs the Rust check' sends the first run of each new commit to both systems, because a new commit has a missing result. That contradicts the goal and the new requirement. D5 applies the rule only where the check of the earlier result ran, which is an edit with the same base, and neither text says so. |
| R-2 | 1 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Scenario: The line is there"],"with the line `Check on macOS: yes` in its description"] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | No task tests the request line with a carriage return at its end. A description from the web form of GitHub has CRLF line ends, so a match of the whole line finds nothing there and the request is lost with no message. |
| R-3 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","D2: A script searches for the conditions at the time of the run"],"The pattern knows `target_os`, `target_vendor`, `target_family`, `target_env`, `target_arch`, `unix` and `windows` in a `cfg`"] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | The pattern of D2 has ten forms, and task 1.1 plans one test for each scenario. The one scenario for a condition passes with `target_os` alone, so a form that is lost from the pattern is not seen. A probe with the git of a Mac shows the danger: `git grep -E` with `\\b` finds no `cfg(unix)` there and gives no error. |
| R-4 | 1 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: An earlier result counts only for the systems that are needed"],"the step gets the answer of D2, and then a missing `rust (macos-latest)` is a doubt"] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  | severity? blocker 0.60 | D5 gives the answer of D2 to the step `earlier`, and no task pins that link or tests an empty answer. Task 2.1 names the matrix, the output and the new step only. If the step gets no value, or runs before the new step, an edit that asks for macOS can reuse a result of Linux only, and `ci-ok` is green. |
| R-5 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","D3: Each other file needs macOS, unless its folder is known"],"`crates/` without each `Cargo.toml` and `build.rs`, `spikes/`, `.agents/`, `openspec/` and `renovate.json`"] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | D3 excludes `spikes/`, `.agents/`, `openspec/`, `renovate.json` and each other file under `crates/`, and no scenario or task tests that such a file needs no macOS. Only the Rust files under `crates/` have a case for that side. A script that drops the list passes each planned test. |
| R-6 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D2: A script searches for the conditions at the time of the run"],"It asks `git grep` for the Rust files with a platform condition, in the test merge and in its first parent."] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | D2 has rust_systems.py read the first parent of the test merge itself, and does not say it takes the base that merged_base.py already names, with its check of the second parent. |
| R-7 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D5: An earlier result counts only for the systems that are needed"],"then a missing `rust (macos-latest)` is a doubt."] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | D5 and D6 make earlier_rust.py and rust_check.py each require the job name rust (macos-latest), with no shared constant for it. |
| R-8 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`scripts/test_rust_systems.py` (new) follows `scripts/test_merged_base.py`, which makes real git repositories."] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | test_rust_systems.py, made to follow test_merged_base.py, would copy its git helper and its isolation of git from the machine, and Reuse plans no shared fixture. |
| R-9 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: A script searches for the conditions at the time of the run"],"On the commit 1dedb50c it finds the 18 files of the issue."] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  | severity? should-fix 0.68 | The pattern of D2 matches 19 Rust files of the repository, not 18. The 18 are the ones under crates/. The other one is spikes/mldsa-handshake/src/main.rs, which names consts::OS, and D3 lists spikes/ as a place whose files cannot differ by platform. |
| R-10 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D3: Each other file needs macOS, unless its folder is known"],"`crates/` without each `Cargo.toml` and `build.rs`"] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  | severity? should-fix 0.70 | crates/mu-cli/build/commit_inputs.rs is a module of the build script, but D3 counts only files named build.rs as build files. A change of this file alone runs Linux only, and no scenario and no item of 'Not covered' names it. |
| R-11 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: A script searches for the conditions at the time of the run"],"`unix` and `windows` in a `cfg`, and `consts::OS`, `consts::FAMILY` and `consts::ARCH`"] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | `git grep` reads one line at a time, so two forms escape the pattern: a `cfg` that is wrapped with `unix` or `windows` on a line of its own, and `use std::env::consts::{ARCH, OS}`. A probe with both forms found neither. No file has them today, and `## Not covered` does not list them. |
| R-12 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Scenario: The words inside another line"],"whose description holds these words only inside a sentence or a comment"] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | The two scenarios of the request disagree on a whole line `Check on macOS: yes` inside an HTML comment of more than one line. The bullet, the quote mark, another letter case and text after `yes` are not decided either. |
| R-13 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"Above the limit the step fails, and `ci-ok` fails with it."] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  | severity? should-fix 0.65 | Above 128 KiB for one variable the step fails and the job `rust` does not run, but the requirement says that an uncertain decision runs both systems. The design has this under the risks and not under `## Not covered`. The description has the same limit, and a long one in a script with 3 bytes for each character can pass it. |
| R-14 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","Not covered"],"If the name changes, `scripts/earlier_rust.py` sees a doubt and runs both systems. A trial pull request shows the name."] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  | severity? should-fix 0.74 | `## Not covered` says what a new name of the skipped job does to `earlier_rust.py`, and leaves out `rust_check.py`. That script needs the start `rust (` also for a skipped job, so another name stops each release after a commit of only text. The trial in the tasks has no step that skips the job `rust`, so it does not show the name. |
| R-15 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: A script searches for the conditions at the time of the run"],"A changed file in one of the two answers needs macOS."] | resolved | resolved in round 2 from fixed bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | `git grep` prints a path with a character outside ASCII in quotes and with octal codes, unless it gets `-z`. The list of the filter action then holds another text for the same file, so a file with a condition would need no macOS. A probe with such a file name shows the quoted form. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .github/pull_request_template.md | 8984c25f6baa1d75c0552ca776ac36078fc01fb4 | sha256:d5f3c5e6eca6412b01c19d62443ec557a42065397ab4203d96df861fa1b6423a |
| .github/workflows/ci.yml | 6cd9861f1a22c56b0a7f6bed6b942dd289b48eb3 | sha256:3cd4ea8cd6997beb78769cea396214f347a0425ac0df56de069648a9679e27dc |
| crates/mu-cli/tests/repo_config.rs | d6929fac32c67f670d7df7f704074f879ab20dc3 | sha256:7a06c7a8ae0cab36ca6bf05d6e97990f7394d87b2358e58d72446c7770b66bb7 |
| docs/src/content/docs/contributing/build.md | 043588ceca20557cad825ddacdb561e4ca7f4a84 | sha256:0cc44a81937010b658ed26b6f769d93412117c1551a4a01131a03828feb1a2b6 |
| docs/src/content/docs/contributing/changelog.md | 6f249c5083c3d9a8eb54d3ec29d6c58e5d9af3de | sha256:d37054137a78b38ae1734bf444d616b915791e147fb3b6e0c85fabfa1950b821 |
| mise.toml | 1d8ee85ad59b23c684175fa3894bb0877f7441dc | sha256:06ad49e0b6da2cb80d48e829fbd78188d5b6e15a093bc2bfd130e35bd90864e7 |
| openspec/changes/change-macos-pr-select/.openspec.yaml | 8a94e28547940345f4d52b628669daea503ef5a1 |  |
| openspec/changes/change-macos-pr-select/clarify.md | 1976df9d067d6bcf187bf91f63f8a2ac6d8c2d1d |  |
| openspec/changes/change-macos-pr-select/design.md | ebfc42dfd3b8aab2645b2e9bc24592875e660a3d |  |
| openspec/changes/change-macos-pr-select/explore.md | dd68873e622865782997ee3ac1204a2e7354faad |  |
| openspec/changes/change-macos-pr-select/proposal.md | e4cdf39861f381e5bee9e7ffd2d7d5aa7e452def |  |
| openspec/changes/change-macos-pr-select/specs/developer-workflow/spec.md | 38c26e422e4dc774ecf7455e096b4cd35f7c9366 |  |
| openspec/changes/change-macos-pr-select/specs/release/spec.md | aaed76d98ab091cd5a28ba9f5a259095b4db928e |  |
| openspec/changes/change-macos-pr-select/tasks.md | sha256:53a0cd93ac7cc538e0fe18bfeb636cb9bf3b658fd13bf0c8e22d165585337bd2 |  |
| openspec/review.json | absent |  |
| scripts/conftest.py | 10827c507879bc708acf20f5638ae4b9966f9e80 | sha256:29302d1251569a36ec6ccf575594a2a0cd1f5b3c576cd7c1887f90e06ea26015 |
| scripts/earlier_rust.py | d9a51f0d4b681ed5223804954b307bcd9ce0b866 | sha256:113ca0b1ec025e6b561ee47c9aca6fbc4023f893b41b63a43f7c6a56d0bdcb04 |
| scripts/rust_check.py | eb64b25544e3495ab8fa83d7f1fc9dfbfe9ed3e9 | sha256:67f7e707e6ba8ff06ea451da473e671d3ff9a770fcb252a5641f5adf353e3cc3 |
| scripts/rust_systems.py | 709ecc731dfe0601804bd020452cdd5dbaca1e2a | sha256:ce4c86c8c5173b5f328f401276ed39456e7842b9eb0f477283ba7551c89f2fe2 |
| scripts/test_earlier_rust.py | 1b5f6e9ae6dbfd58b65e6b3c35f932b8de7ace7a | sha256:b56937f6f715a803a18b0828e90912398c9555e041d7e72bd2384e01c007c570 |
| scripts/test_merged_base.py | 1f18b301cf41b7e0d06c857f39980f6523f85703 | sha256:9c6012466ecbba0cc778a4e6d07e915dc80a1e11a3a714c323c6a98165f439cd |
| scripts/test_rust_check.py | 0a3f12f86a83efb831ad35e72707858be3d7ec3e | sha256:f550b5f8c6548df214ef9d155a3005814f49f124f2e3ee0707d2c50791b0e109 |
| scripts/test_rust_systems.py | e3fe29213a3ac79c9ccfc4decc33274e74a74284 | sha256:2a43573f6f61101f7688af6447d542d33a1ae48cd744ec6ed9509dfb0ab056a0 |

## Plan review (2026-12-30)

Verdict approve-with-notes at head 861e445260fd6c274dcd6ec8994725e21487c6ac.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | should-fix | in-change | Read as written, the requirement 'A doubt runs the Rust check' sends the first run of each new commit to both systems, because a new commit has a missing result. That contradicts the goal and the new requirement. D5 applies the rule only where the check of the earlier result ran, which is an edit with the same base, and neither text says so. | specs/developer-workflow/spec.md > Requirement: A doubt runs the Rust check — "a job that runs SHALL run on Linux and on macOS. They do not prove it after a missing result" | Limit the requirement to an edit that keeps the base branch, for example 'WHEN an edit asks for the earlier results and they do not prove ...'. In D5, state that the output `macos` tests for `passed == 'false'`, so a step that did not run is no doubt. |  |  | unmet-requirement |
| R-2 | plan-edges | should-fix | in-change | No task tests the request line with a carriage return at its end. A description from the web form of GitHub has CRLF line ends, so a match of the whole line finds nothing there and the request is lost with no message. | specs/developer-workflow/spec.md > Scenario: The line is there — "with the line `Check on macOS: yes` in its description" | In task 1.1, add a case to scripts/test_rust_systems.py whose description is `Text\\r\\nCheck on macOS: yes\\r\\nMore`, and assert that macOS is needed and that the request is the reason. Add a case with an empty description, which is no request. |  |  | wrong-behaviour |
| R-3 | plan-edges | should-fix | in-change | The pattern of D2 has ten forms, and task 1.1 plans one test for each scenario. The one scenario for a condition passes with `target_os` alone, so a form that is lost from the pattern is not seen. A probe with the git of a Mac shows the danger: `git grep -E` with `\\b` finds no `cfg(unix)` there and gives no error. | design.md > D2: A script searches for the conditions at the time of the run — "The pattern knows `target_os`, `target_vendor`, `target_family`, `target_env`, `target_arch`, `unix` and `windows` in a " | In task 1.1, plan one case per form: `target_os`, `target_vendor`, `target_family`, `target_env`, `target_arch`, `cfg(unix)`, `cfg(windows)`, `consts::OS`, `consts::FAMILY` and `consts::ARCH`. Add the near miss `use std::os::unix::fs::PermissionsExt as _;`, which needs no macOS. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | D5 gives the answer of D2 to the step `earlier`, and no task pins that link or tests an empty answer. Task 2.1 names the matrix, the output and the new step only. If the step gets no value, or runs before the new step, an edit that asks for macOS can reuse a result of Linux only, and `ci-ok` is green. | design.md > D5: An earlier result counts only for the systems that are needed — "the step gets the answer of D2, and then a missing `rust (macos-latest)` is a doubt" | In task 1.2, add the case of an empty or unknown need with a result of Linux only: the script answers that the commit did not pass. In task 2.1, let `decision_gaps` check the variable that gives the need to the step `earlier`, and that the new step stands before it. |  | severity? blocker 0.60 | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | D3 excludes `spikes/`, `.agents/`, `openspec/`, `renovate.json` and each other file under `crates/`, and no scenario or task tests that such a file needs no macOS. Only the Rust files under `crates/` have a case for that side. A script that drops the list passes each planned test. | design.md > D3: Each other file needs macOS, unless its folder is known — "`crates/` without each `Cargo.toml` and `build.rs`, `spikes/`, `.agents/`, `openspec/` and `renovate.json`" | In task 1.1, add cases that need no macOS: `spikes/Cargo.toml`, `.agents/skills/a.py`, `openspec/config.yaml`, `renovate.json` and `crates/mu-proto/proto/mu/v1/portal.proto`. Add the other side of each limit: `crates/a/Cargo.toml`, `crates-new/a.txt` and `sub/renovate.json` need macOS. |  |  | false-test |
| R-6 | plan-fit | should-fix | in-change | D2 has rust_systems.py read the first parent of the test merge itself, and does not say it takes the base that merged_base.py already names, with its check of the second parent. | design.md > D2: A script searches for the conditions at the time of the run — "It asks `git grep` for the Rust files with a platform condition, in the test merge and in its first parent." | State in D2 and task 1.1 that the task ci:rust-systems gets the base from steps.merge.outputs.base, that an empty base needs macOS, and that the script derives no base of its own. Name scripts/merged_base.py in Reuse for it. |  |  | drift |
| R-7 | plan-fit | should-fix | in-change | D5 and D6 make earlier_rust.py and rust_check.py each require the job name rust (macos-latest), with no shared constant for it. | design.md > D5: An earlier result counts only for the systems that are needed — "then a missing `rust (macos-latest)` is a doubt." | Name in D5, D6 and Reuse one constant for the macOS job name in scripts/rust_check.py, which earlier_rust.py imports beside LIMIT, Refused and gh. |  |  | drift |
| R-8 | plan-fit | should-fix | in-change | test_rust_systems.py, made to follow test_merged_base.py, would copy its git helper and its isolation of git from the machine, and Reuse plans no shared fixture. | design.md > Reuse — "`scripts/test_rust_systems.py` (new) follows `scripts/test_merged_base.py`, which makes real git repositories." | Plan in Reuse and task 1.1 a scripts/conftest.py fixture, with the git helper and the isolation of test_merged_base.py, that test_merged_base.py and test_rust_systems.py both use. |  |  | drift |
| R-9 | plan-approach | suggestion | in-change | The pattern of D2 matches 19 Rust files of the repository, not 18. The 18 are the ones under crates/. The other one is spikes/mldsa-handshake/src/main.rs, which names consts::OS, and D3 lists spikes/ as a place whose files cannot differ by platform. | design.md > D2: A script searches for the conditions at the time of the run — "On the commit 1dedb50c it finds the 18 files of the issue." | Say in D2 that the 18 files are the ones under crates/, and say if a match under spikes/ needs macOS. The scenario 'A Rust file with a platform condition' says that it does. |  | severity? should-fix 0.68 |  |
| R-10 | plan-approach | suggestion | in-change | crates/mu-cli/build/commit_inputs.rs is a module of the build script, but D3 counts only files named build.rs as build files. A change of this file alone runs Linux only, and no scenario and no item of 'Not covered' names it. | design.md > D3: Each other file needs macOS, unless its folder is known — "`crates/` without each `Cargo.toml` and `build.rs`" | Count the files of a build/ folder beside a build.rs as build files, or list the case under 'Not covered'. |  | severity? should-fix 0.70 |  |
| R-11 | plan-edges | suggestion | in-change | `git grep` reads one line at a time, so two forms escape the pattern: a `cfg` that is wrapped with `unix` or `windows` on a line of its own, and `use std::env::consts::{ARCH, OS}`. A probe with both forms found neither. No file has them today, and `## Not covered` does not list them. | design.md > D2: A script searches for the conditions at the time of the run — "`unix` and `windows` in a `cfg`, and `consts::OS`, `consts::FAMILY` and `consts::ARCH`" | Let the pattern match `env::consts` itself, and list a wrapped `cfg` with only `unix` or `windows` under `## Not covered`. Those two names have the same value on Linux and on macOS. |  |  |  |
| R-12 | plan-edges | suggestion | in-change | The two scenarios of the request disagree on a whole line `Check on macOS: yes` inside an HTML comment of more than one line. The bullet, the quote mark, another letter case and text after `yes` are not decided either. | specs/developer-workflow/spec.md > Scenario: The words inside another line — "whose description holds these words only inside a sentence or a comment" | Limit the scenario to a comment on one line, and list the whole line in a longer comment under `## Not covered`: it runs macOS without need. State which prefixes, letter cases and text after `yes` count, and give each one a case in task 1.1. |  |  |  |
| R-13 | plan-edges | suggestion | in-change | Above 128 KiB for one variable the step fails and the job `rust` does not run, but the requirement says that an uncertain decision runs both systems. The design has this under the risks and not under `## Not covered`. The description has the same limit, and a long one in a script with 3 bytes for each character can pass it. | design.md > Risks / Trade-offs — "Above the limit the step fails, and `ci-ok` fails with it." | Add the limit to `## Not covered` for the list of files and for the description, with the result: the check fails and nothing is skipped. |  | severity? should-fix 0.65 |  |
| R-14 | plan-edges | suggestion | in-change | `## Not covered` says what a new name of the skipped job does to `earlier_rust.py`, and leaves out `rust_check.py`. That script needs the start `rust (` also for a skipped job, so another name stops each release after a commit of only text. The trial in the tasks has no step that skips the job `rust`, so it does not show the name. | design.md > Not covered — "If the name changes, `scripts/earlier_rust.py` sees a doubt and runs both systems. A trial pull request shows the name." | Add the effect on `scripts/rust_check.py` to that item. Add a step to the trial: edit the title after the check passed, and read the name of the skipped job `rust`. |  | severity? should-fix 0.74 |  |
| R-15 | plan-edges | suggestion | in-change | `git grep` prints a path with a character outside ASCII in quotes and with octal codes, unless it gets `-z`. The list of the filter action then holds another text for the same file, so a file with a condition would need no macOS. A probe with such a file name shows the quoted form. | design.md > D2: A script searches for the conditions at the time of the run — "A changed file in one of the two answers needs macOS." | Read the answer of `git grep` with `-z`, and use a name such as `é.rs` in one case of task 1.1. |  |  |  |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
