---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-30T03:02:35+00:00
head: 861e445260fd6c274dcd6ec8994725e21487c6ac
round: 1
next_id: 16
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| For a pull request, the job `rust` runs on macOS only for a change of one of these files: a Rust file with a `cfg` for an operating system, or a build file. | goal | A pull request runs the Rust check on macOS only where the platform can matter |
| Each other pull request runs the job on Linux only. | goal | A pull request runs the Rust check on macOS only where the platform can matter |
| A push to `main` runs both systems, as today. | goal | A pull request runs the Rust check on macOS only where the platform can matter |
| A skipped macOS leg must not hide a leg that failed or was cancelled. | goal | A pull request runs the Rust check on macOS only where the platform can matter; A doubt runs the Rust check |
| For a pull request, the job `affected` also decides if the job `rust` needs macOS. It needs macOS for a Rust file with a platform condition, for a build file, and for each doubt. Otherwise the job runs on Linux only. | what-changes | A pull request runs the Rust check on macOS only where the platform can matter |
| A script reads the changed files and searches for the platform conditions at the time of the run. No list of Rust files is kept. | what-changes | A pull request runs the Rust check on macOS only where the platform can matter |
| The line `Check on macOS: yes` in the description of a pull request asks for the macOS job by hand. | what-changes | A pull request can ask for the macOS check |
| The matrix of the job `rust` gets its systems from the decision. So a system that is not needed has no job, and nothing is skipped. | what-changes | A pull request runs the Rust check on macOS only where the platform can matter; One task builds mu for use |
| An edit of a pull request reuses an earlier result only if it holds a passed macOS job where the pull request needs one. After a doubt about the earlier result, the job runs on both systems. | what-changes | An edit reuses a passed Rust result; A doubt runs the Rust check |
| The release gate accepts a Rust check of `main` only if it holds a passed macOS job. | what-changes | A final version needs a passed Rust check |
| The Contributing pages `build` and `changelog` and the template of a pull request state the rule and the line. | what-changes | task 3.1; task 3.2; task 3.3 |

## Findings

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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 861e445260fd6c274dcd6ec8994725e21487c6ac | e14ae636293c17490f37eb4d9ca3229cda76fde48f9f78794ad5a943df1f99da | 393f2bab3976 | approve-with-notes | 15 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: Not checked, because it needs GitHub, git history or the network: the two run ids of the table in Context, the counts of the commits of December and of the open pull requests, the 28 KiB of paths, and the source of the filter action at its pinned commit.
- plan-approach: Checked at head: the pattern finds 18 Rust files under crates/, no module declaration stands under a platform condition of another file, and both scripts find the job by the start `rust (`.
- plan-approach: Two edits while a run is in progress cancel the waiting run, which scripts/earlier_rust.py reads as a doubt. With D5 such a pull request then also uses the macOS runner. This follows the rule that each doubt runs both systems, but the list of choices in proposal.md names only the edit after a failed check.
- plan-edges: I1: The job rust leaves macOS out only after an answer that is false \| enforced at .github/workflows/ci.yml, the matrix of D1 \| boundary test ci_skips_rust_by_the_decision_only and ci_runs_the_build_task, task 2.1. The missing answer holds by the comparison with 'false'.
- plan-edges: I2: An answer that macOS is not needed has a base commit, a list of files and two answers of git \| enforced at scripts/rust_systems.py (new) \| boundary test test_a_doubt_needs_macos, task 1.1. git grep ends with 1 for no match and with a higher status for an error, so the two need different answers.
- plan-edges: I3: ci-ok permits no other skip than today \| enforced at .github/workflows/ci.yml \| boundary test ci_ok_covers_every_job, which exists and tests two wider lists.
- plan-edges: I4: A release never passes on a Rust check with no macOS job \| enforced at scripts/rust_check.py \| boundary test test_a_check_with_no_macos_job, task 1.3. Put a passed commit behind the one with Linux only, so that a gate that goes past it fails the test.
- plan-edges: I5: After a doubt about the earlier result both systems run \| enforced at the output macos of the job affected \| boundary test ci_skips_rust_by_the_decision_only, task 2.1.
- plan-edges: I6: An earlier result with no macOS job never counts where macOS is needed \| enforced at scripts/earlier_rust.py \| boundary test in scripts/test_earlier_rust.py, task 1.2. The link in the workflow has no test, see ped-3.
- plan-edges: I7: The request line always needs macOS, whatever files changed \| enforced at scripts/rust_systems.py (new) \| boundary test in task 1.1, with no CRLF case, see ped-1.
- plan-edges: I8: The request line never starts the job rust for skipped paths only \| enforced at the output rust of the job affected \| boundary test ci_skips_rust_by_the_decision_only, which pins that output without the request.
- plan-edges: I9: A push to main always runs both systems \| enforced at .github/workflows/ci.yml, no answer for a push \| boundary test ci_skips_rust_by_the_decision_only, task 2.1.
- plan-edges: The enforcement script rust_systems.py does not exist yet, so the probe ran git grep with the forms of D2 on small files under the handoff directory.
- plan-edges: The tests of both scripts use the names rust (linux) and rust (macos). They need the real name rust (macos-latest), also in the stand-in GH of test_rust_check.py, which has a Linux job only.
- plan-fit: For pfi-3, scripts/test_release_tap.py and scripts/test_homebrew_cask.py also isolate git, each in its own form; the block that the change would copy is the one of test_merged_base.py.
- plan-fit: The other rows of Reuse fit: the script, the mise task, the guards in repo_config.rs and the line search each name the closest existing pattern, and no library row applies.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: A doubt runs the Rust check"],"a job that runs SHALL run on Linux and on macOS. They do not prove it after a missing result"] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | Read as written, the requirement 'A doubt runs the Rust check' sends the first run of each new commit to both systems, because a new commit has a missing result. That contradicts the goal and the new requirement. D5 applies the rule only where the check of the earlier result ran, which is an edit with the same base, and neither text says so. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Scenario: The line is there"],"with the line `Check on macOS: yes` in its description"] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | No task tests the request line with a carriage return at its end. A description from the web form of GitHub has CRLF line ends, so a match of the whole line finds nothing there and the request is lost with no message. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D2: A script searches for the conditions at the time of the run"],"The pattern knows `target_os`, `target_vendor`, `target_family`, `target_env`, `target_arch`, `unix` and `windows` in a `cfg`"] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | The pattern of D2 has ten forms, and task 1.1 plans one test for each scenario. The one scenario for a condition passes with `target_os` alone, so a form that is lost from the pattern is not seen. A probe with the git of a Mac shows the danger: `git grep -E` with `\\b` finds no `cfg(unix)` there and gives no error. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: An earlier result counts only for the systems that are needed"],"the step gets the answer of D2, and then a missing `rust (macos-latest)` is a doubt"] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  | severity? blocker 0.60 | D5 gives the answer of D2 to the step `earlier`, and no task pins that link or tests an empty answer. Task 2.1 names the matrix, the output and the new step only. If the step gets no value, or runs before the new step, an edit that asks for macOS can reuse a result of Linux only, and `ci-ok` is green. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: Each other file needs macOS, unless its folder is known"],"`crates/` without each `Cargo.toml` and `build.rs`, `spikes/`, `.agents/`, `openspec/` and `renovate.json`"] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | D3 excludes `spikes/`, `.agents/`, `openspec/`, `renovate.json` and each other file under `crates/`, and no scenario or task tests that such a file needs no macOS. Only the Rust files under `crates/` have a case for that side. A script that drops the list passes each planned test. |
| R-6 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: A script searches for the conditions at the time of the run"],"It asks `git grep` for the Rust files with a platform condition, in the test merge and in its first parent."] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | D2 has rust_systems.py read the first parent of the test merge itself, and does not say it takes the base that merged_base.py already names, with its check of the second parent. |
| R-7 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: An earlier result counts only for the systems that are needed"],"then a missing `rust (macos-latest)` is a doubt."] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | D5 and D6 make earlier_rust.py and rust_check.py each require the job name rust (macos-latest), with no shared constant for it. |
| R-8 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`scripts/test_rust_systems.py` (new) follows `scripts/test_merged_base.py`, which makes real git repositories."] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | test_rust_systems.py, made to follow test_merged_base.py, would copy its git helper and its isolation of git from the machine, and Reuse plans no shared fixture. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: A script searches for the conditions at the time of the run"],"On the commit 1dedb50c it finds the 18 files of the issue."] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  | severity? should-fix 0.68 | The pattern of D2 matches 19 Rust files of the repository, not 18. The 18 are the ones under crates/. The other one is spikes/mldsa-handshake/src/main.rs, which names consts::OS, and D3 lists spikes/ as a place whose files cannot differ by platform. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: Each other file needs macOS, unless its folder is known"],"`crates/` without each `Cargo.toml` and `build.rs`"] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  | severity? should-fix 0.70 | crates/mu-cli/build/commit_inputs.rs is a module of the build script, but D3 counts only files named build.rs as build files. A change of this file alone runs Linux only, and no scenario and no item of 'Not covered' names it. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: A script searches for the conditions at the time of the run"],"`unix` and `windows` in a `cfg`, and `consts::OS`, `consts::FAMILY` and `consts::ARCH`"] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | `git grep` reads one line at a time, so two forms escape the pattern: a `cfg` that is wrapped with `unix` or `windows` on a line of its own, and `use std::env::consts::{ARCH, OS}`. A probe with both forms found neither. No file has them today, and `## Not covered` does not list them. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Scenario: The words inside another line"],"whose description holds these words only inside a sentence or a comment"] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | The two scenarios of the request disagree on a whole line `Check on macOS: yes` inside an HTML comment of more than one line. The bullet, the quote mark, another letter case and text after `yes` are not decided either. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"Above the limit the step fails, and `ci-ok` fails with it."] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  | severity? should-fix 0.65 | Above 128 KiB for one variable the step fails and the job `rust` does not run, but the requirement says that an uncertain decision runs both systems. The design has this under the risks and not under `## Not covered`. The description has the same limit, and a long one in a script with 3 bytes for each character can pass it. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Not covered"],"If the name changes, `scripts/earlier_rust.py` sees a doubt and runs both systems. A trial pull request shows the name."] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  | severity? should-fix 0.74 | `## Not covered` says what a new name of the skipped job does to `earlier_rust.py`, and leaves out `rust_check.py`. That script needs the start `rust (` also for a skipped job, so another name stops each release after a commit of only text. The trial in the tasks has no step that skips the job `rust`, so it does not show the name. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: A script searches for the conditions at the time of the run"],"A changed file in one of the two answers needs macOS."] | fixed | bd07c50acadb275bd4ec9362c8d19c6b8b22089a | 1 |  |  | `git grep` prints a path with a character outside ASCII in quotes and with octal codes, unless it gets `-z`. The list of the filter action then holds another text for the same file, so a file with a condition would need no macOS. A probe with such a file name shows the quoted form. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/change-macos-pr-select/.openspec.yaml | 8a94e28547940345f4d52b628669daea503ef5a1 |  |
| openspec/changes/change-macos-pr-select/clarify.md | 1976df9d067d6bcf187bf91f63f8a2ac6d8c2d1d |  |
| openspec/changes/change-macos-pr-select/design.md | bb70270c5a56f38054d1a3450d38f3a2aa48beb2 |  |
| openspec/changes/change-macos-pr-select/explore.md | dd68873e622865782997ee3ac1204a2e7354faad |  |
| openspec/changes/change-macos-pr-select/proposal.md | 608a37da6e055b63e249d74b8486f710a982525d |  |
| openspec/changes/change-macos-pr-select/specs/developer-workflow/spec.md | 57718e0f61a17068e36063bb218762ea02026598 |  |
| openspec/changes/change-macos-pr-select/specs/release/spec.md | aaed76d98ab091cd5a28ba9f5a259095b4db928e |  |
| openspec/changes/change-macos-pr-select/tasks.md | sha256:3b99b1db5c5cad47b7f3e86a787ff70dbe590b5ef0f30c5b4ddaea9d9fcb4215 |  |
