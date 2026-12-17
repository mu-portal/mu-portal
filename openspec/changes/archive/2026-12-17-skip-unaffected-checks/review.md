---
verdict: approve
phase: implementation
reviewed_at: 2026-12-17T16:04:48+00:00
head: c0bd75dfb63ac55164719ffdf22168ae7926c800
round: 6
next_id: 27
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
| 1 | plan | pass | 97368785b037b631bff46783ef1157ba9737a318 | ddfd501d4741b65f5e8b548fc5922d6c10bf0bdbd84a7987ef4c6cda47e106f8 | c1a85b92d666 | changes-requested | 2 | 0 | 0 | 0 |  |
| 2 | plan | pass | a5bb58aa6f9d79660c3c71d7570e5214fa25184f | 5b6de59511ae88a42db9028ccc2d9e26173d4c44e1806b352ef367a7fc0e0547 | 4aced66d48ae | changes-requested | 10 | 0 | 0 | 2 | The owner asked for a review of the plan, and round 1 stopped at the spec check before an agent ran. |
| 3 | plan | check | e22cd31c7c5526e33c8df8a4dc5ebebd4f3bb17c | 00e60589a8554d11e957d423f75be0f4b18052e0e547fe9f968e1bb9e53db038 | deae0e323bb3 | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | e07b55ab538f58ff285690ecc09e70aadcb6f72a | 737ac2813a59b73f6fd1f1f607e286846008a64c8151b3d679cb4543725ad86d | deae0e323bb3 | changes-requested | 13 | 0 | 0 | 10 |  |
| 5 | implementation | pass | 55729075cc3328b7851289e9444601f28ce5c80b | 6487fe7d7e73b4e3c5945afbbb6b14cd5a50c7853e57882ee08ebc729e07eb75 | df93027282d7 | changes-requested | 1 | 0 | 1 | 12 |  |
| 6 | implementation | pass | c0bd75dfb63ac55164719ffdf22168ae7926c800 | ea6ca6cd6b7c9a5a7ad29c01b7428c1c15900de45be6968cec35b7d765157685 | fc8c4d064a82 | approve | 0 | 0 | 0 | 2 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One list of paths decides the skip of the Rust check | MET | hk.pkl:7 — "local skippedPaths = List("openspec/changes/**", "openspec/specs/**", "architecture/**", "docs/**")"; .github/workflows/ci.yml:44 — "read:"; .github/workflows/ci.yml:65 — "sparse-checkout: \|"; crates/mu-cli/tests/repo_config.rs:1344 — "assert_eq!(path_list_gaps(&ci, &hk), none);"; crates/mu-cli/tests/repo_config.rs:1399 — "assert_eq!(path_list_gaps(&ci.replace(from, to), &hk), [gap], "{case}");" |  | 6 |
| CI skips the Rust job for a change that cannot break it | MET | .github/workflows/ci.yml:24 — "rust: ${{ steps.filter.outputs.other != 'false' \|\| steps.filter.outputs.read != 'false' }}"; .github/workflows/ci.yml:29 — "if: github.event_name == 'pull_request'"; .github/workflows/ci.yml:52 — "if: needs.affected.outputs.rust != 'false'"; crates/mu-cli/tests/repo_config.rs:1438 — "assert_eq!(decision_gaps(&ci), none);"; crates/mu-cli/tests/repo_config.rs:1504 — "assert_eq!(decision_gaps(&ci.replace(from, to)), [gap], "{case}");" |  | 6 |
| The Rust job has no skipped file | MET | .github/workflows/ci.yml:64 — "sparse-checkout-cone-mode: false"; .github/workflows/ci.yml:70 — "!docs/**"; crates/mu-cli/tests/repo_config.rs:539 — "if sparse != patterns {"; crates/mu-cli/tests/repo_config.rs:1386 — ""a read path before the skipped paths"," |  | 6 |
| The push hook skips the Rust check for a push that cannot break it | MET | hk.pkl:20 — "(hook_stdin contains (' ' + from_ref + '\\\\n') ? from_ref + '..' : 'refs/remotes/origin/main...') + to_ref"; hk.pkl:78 — "hook_stdin matches '\\\\n.' or not exec_ok("; crates/mu-cli/tests/repo_config.rs:642 — "} else if check != step"; crates/mu-cli/tests/repo_config.rs:1319 — "["the push check can miss a change"]," |  | 6 |
| Hooks call the tasks | MET | hk.pkl:84 — "glob = List("docs/**", "architecture/**")"; hk.pkl:79 — "check = "mise run check""; hk.pkl:62 — "["secrets"] = (Builtins.gitleaks) { scan = "staged" }"; crates/mu-cli/tests/repo_config.rs:1184 — "assert_eq!(hook_gaps(&repo_file("hk.pkl")), none);"; crates/mu-cli/tests/repo_config.rs:1286 — "assert_eq!(hook_gaps(&pkl(&steps, &hooks)), [gap], "{case}");" |  | 6 |
| The main branch requires the checks | MET | .github/workflows/ci.yml:122 — "needs: [affected, rust, docs, hooks, commits]"; .github/workflows/ci.yml:130 — "allowed-skips: commits${{ needs.affected.outputs.rust == 'false' && ', rust' \|\| '' }}"; crates/mu-cli/tests/repo_config.rs:1578 — "assert!(ruleset_requires_aggregate("; crates/mu-cli/tests/repo_config.rs:1616 — "assert_eq!(aggregate_gaps(&repo_file(".github/workflows/ci.yml")), none);"; crates/mu-cli/tests/repo_config.rs:1668 — "assert_eq!(aggregate_gaps(&changed), [other_skips], "{case}");" |  | 6 |
| One task builds mu for use | MET | .github/workflows/ci.yml:77 — "- run: mise run build"; mise.toml:76 — "mv -f "$new/mu" target/local/mu"; crates/mu-cli/tests/repo_config.rs:1098 — "assert_eq!(build_job_gaps(&repo_file(".github/workflows/ci.yml")), none);"; crates/mu-cli/tests/build_task.rs:107 — "assert_eq!(workspace.placed(), "new signed");"; crates/mu-cli/tests/build_task.rs:162 — "assert_eq!(workspace.placed(), "old", "{tool} {script}");" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The copies of the list are equal | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 6 |
| A copy with another path fails | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 6 |
| The decision is to run unless the answer is no | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 6 |
| A push to main runs the job | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 6 |
| The job rust follows the decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 6 |
| The checkout leaves the skipped paths out | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 6 |
| The condition asks git for the pushed changes | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 6 |
| A push of two refs | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 6 |
| A forced push that drops a commit | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 6 |
| A weaker condition fails | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 6 |
| A file filter in place of the condition fails | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 6 |
| The hook file wires the tasks | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 6 |
| The hook file wires the new checks | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 6 |
| A scan or a docs check in the wrong place fails | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 6 |
| The explicit hook keeps the top-level steps | hk.pkl: hk run pre-commit --all --plan --json | covered | pass | 6 |
| The ruleset names the aggregate check | crates/mu-cli/tests/repo_config.rs: ruleset_requires_ci_ok | covered | pass | 6 |
| The aggregate check covers every job | crates/mu-cli/tests/repo_config.rs: ci_ok_covers_every_job | covered | pass | 6 |
| The aggregate check accepts a decided skip only | crates/mu-cli/tests/repo_config.rs: ci_ok_covers_every_job | covered | pass | 6 |
| A skip of rust with no decision fails | crates/mu-cli/tests/repo_config.rs: ci_ok_covers_every_job | covered | pass | 6 |
| The build task builds and places the binary | crates/mu-cli/tests/build_task.rs: build_task_builds_signs_and_places_mu | covered | pass | 6 |
| A failed step keeps the older file | crates/mu-cli/tests/build_task.rs: build_task_keeps_the_older_mu_after_a_failure | covered | pass | 6 |
| CI runs the build task | crates/mu-cli/tests/repo_config.rs: ci_runs_the_build_task | covered | pass | 6 |
| An unchanged build stays in place | crates/mu-cli/tests/build_task.rs: build_task_leaves_an_unchanged_build | covered | pass | 6 |
| A change places a new build | crates/mu-cli/tests/build_task.rs: build_task_places_a_changed_build | covered | pass | 6 |
| A checksum that fails stops the task | crates/mu-cli/tests/build_task.rs: build_task_stops_on_a_failed_checksum | covered | pass | 6 |
| A failed write of the stamp | crates/mu-cli/tests/build_task.rs: build_task_warns_on_a_failed_stamp | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `mise run lint:actions`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_skips_rust_by_the_decision_only)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_runs_the_build_task)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_ok_covers_every_job)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=hooks_call_the_tasks)'`
- exit 0: `mise run hooks:check`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=one_path_list_decides_the_skip)'`
- exit 0: `wt hook pre-start --dry-run project:`
- exit 0: `mise run docs:check`
- exit 0: `gh issue view 592 --comments`
- exit 0: `hk run pre-commit --all --plan --json | jq -e '[.steps[] | select(.status == "included") | .name] | contains(["fmt", "specs", "audit", "secrets"])'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ruleset_requires_ci_ok)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_builds_signs_and_places_mu)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_the_mu_that_cargo_built)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_keeps_the_older_mu_after_a_failure)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_leaves_an_unchanged_build)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_a_changed_build)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_stops_on_a_failed_checksum)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_warns_on_a_failed_stamp)'`
- exit 0: `gh pr checks`
- exit 0: `mise run check`

## Dropped

None.

## Lens notes

- verify: The rows R-25 and R-26 are gone. The delta and the page build.md now limit the rule of docs:check to a text file that a push adds or edits, and a verification run reads the plan of the pre-commit hook.
- verify: A push of two refs still runs docs:check for a text file in the second ref: hk 2.16.0 collects the files of every pushed range (hook.rs, files_between_refs for each of ref_ranges), and not only those of the first ref.
- verify: unlisted-edge: a forced push that only drops a commit with an edit of a page runs no docs:check, because hk compares from the merge base. No pushed commit adds or edits a file there, so the requirement is not broken, and CI runs the job docs.
- verify: If the filter step fails, the job rust is skipped and ci-ok fails. This is a failed decision and not an uncertain one: the goal of .openspec.yaml asks for exactly this, and D3 and D4 record it.
- verify: The tests in repo_config.rs read ci.yml and hk.pkl, which are the code that this change delivers. A change of either file makes them fail, so they are not graded as not-our-code.
- verify: The test build_task_keeps_the_older_mu_after_a_failure has no case where only cp fails. The case of a cargo that writes no file stops at the checksum before the copy. The change does not touch that script, and set -eu ends it on a failed cp.
- verify: The results of tasks 2.3, 3.2 and 4.1 are in the pull request and in issue #592, which this agent cannot read. The verification runs `gh pr checks` and `gh issue view 592 --comments` ended with exit code 0.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"validate specs/developer-workflow/spec.md - WARNING: MODIFIED \\"Hooks call the tasks\\": Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into sep"] | resolved | resolved in round 2 from fixed 1a317bcd3f6399ef58de85e48b16c4a5c6bbbe87 | 1 |  |  | spec_check.py: validate specs/developer-workflow/spec.md - WARNING: MODIFIED "Hooks call the tasks": Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior. |
| R-2 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"citation design.md `dorny/paths-filter` ## Reuse cites a path that does not exist; mark it (new) or (removed)"] | resolved | resolved in round 2 from fixed 1a317bcd3f6399ef58de85e48b16c4a5c6bbbe87 | 1 |  |  | spec_check.py: citation design.md `dorny/paths-filter` ## Reuse cites a path that does not exist; mark it (new) or (removed) |
| R-3 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: The job rust follows the decision"],"it needs the job `affected`, and its condition is that the output is not false"] | resolved | resolved in round 4 from fixed 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | D3 gives the job rust an if, but the scenario "CI runs the build task" of the existing requirement "One task builds mu for use" says that the job has no if. The delta does not modify that requirement. The test ci_runs_the_build_task reads the real ci.yml and reports a gap for a job with an if, and no task changes it. So the specs contradict each other and mise run check fails. |
| R-4 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: The condition asks git for the pushed changes"],"its condition compares the two ends of the push with git, with no detection of renames"] | resolved | resolved in round 4 from fixed 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | The condition of D7 uses three dots, so git compares the merge base with the new end, not the two ends of the push. A force push that drops a Rust commit from the remote branch, and keeps or adds only skipped files, shows no Rust file. The hook then skips the check, although the push changes or deletes a Rust file on the remote branch. |
| R-5 | 2 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","D7: A condition in `hk.pkl` asks git"],"local read = List("] | resolved | resolved in round 4 from fixed 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | The `hk.pkl` text of D7 does not load: `read` is a keyword of Pkl. A run with hk 2.16.0 stops with "Keyword `read` is not allowed here.", so every hook fails and each push is refused. |
| R-6 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The push hook skips the Rust check for a push that cannot break it"],"WHEN each file that a push adds, changes, moves or deletes is under a skipped path and under no read path, the hook before a push SHALL NOT call the `check` task. For each other push"] | resolved | resolved in round 4 from fixed 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | A forced push that drops a pushed Rust commit skips the check. `<from>...<to>` compares with the merge base, which is then the new tip, so the diff is empty. A trial with hk 2.16.0 skipped the step, and a diff of the two commits showed the Rust file. |
| R-7 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The Rust job has no skipped file"],"So a Rust test that reads a skipped file fails in that job."] | resolved | resolved in round 4 from fixed 4133086b278b45158173dabedccd245506d52b28 | 2 |  | severity? should-fix 0.65 | A new test that lists a directory under a skipped path passes in the job `rust`. The read paths keep `docs/src/content/docs/`, `guides/` and `contributing/` in the sparse checkout, so the test sees `client.md` or `spikes.md` only and reports nothing. The job on `main` has the same checkout, so no CI run reads the other pages. |
| R-8 | 2 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D8: No tool for the warm build of a new worktree in this change"],"Both are configuration of a machine."] | resolved | resolved in round 4 from fixed 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | D8 rejects the copy of target/ because it is configuration of a machine. The documentation of worktrunk says that a project file, .config/wt.toml, is checked into the repository and holds such hooks. The second fact of D8 is about sccache alone. So no valid reason is left against the copy, and the owner decides about the warm build on a wrong one. |
| R-9 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: The step `check` runs if git cannot compare the commits"] | resolved | resolved in round 4 from fixed 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | I4 names `hooks_call_the_tasks` as its test, but task 2.1 plans no case for a commit that git cannot compare. A condition that reads the output of `git diff --name-only` gets no text on an error, skips the check, and matches none of the five planned cases. |
| R-10 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: The condition asks git for the pushed changes"],"that no file under the read paths changed"] | resolved | resolved in round 4 from fixed 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | No planned case of the hook has a condition that leaves out the comparison of the read paths. `one_path_list_decides_the_skip` compares the lists, so a list in `hk.pkl` that the condition does not use passes it, and a push of only `guides/client.md` then skips its test. |
| R-11 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: The decision is to run unless the answer is no"],"a pull request with 3,000 changed files or more gives true"] | resolved | resolved in round 4 from fixed 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | The planned case is an output with no limit at all. An output with `> 3000` gives false for exactly 3,000 files, and no planned case holds that edge. |
| R-12 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: The decision is to run unless the answer is no"],"false for a file under the read paths"] | resolved | resolved in round 4 from fixed 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | No planned case of `ci_skips_rust_by_the_decision_only` has an output that reads only one of the two answers. An output that reads only `other` skips `rust` for a change of only a read path such as `guides/client.md`. |
| R-13 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: Hooks call the tasks"],"and the `docs:check` task if the push changes `docs/` or `architecture/`"] | resolved | resolved in round 5 from fixed ff72a5acea80ad80729831c102f484cc76bb3fa1 | 4 |  | severity? should-fix 0.76 | The modified requirement says that the hook before a push calls docs:check if the push changes docs/ or architecture/. The step docs has a glob, and hk gives that glob no deleted file, so a push that only deletes a page does not call the task. proposal.md leaves this step out of the change, but the delta spec still states the rule with no exception, and Not covered of design.md does not list the input. |
| R-14 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. The proof and the checks"],"- [ ] 4.1 Open the pull request of the change. Then open two draft pull requests whose base is the branch of the change"] | resolved | resolved in round 5 from fixed 019fea35f1a6df67548d44f5b858c134efd97508 | 4 |  |  | Task 4.1 is not done. No run on GitHub yet shows that a change of only OpenSpec files skips rust and passes ci-ok, and that a Rust change runs rust. |
| R-15 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. The proof and the checks"],"- [ ] 4.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none"] | resolved | resolved in round 5 from fixed 019fea35f1a6df67548d44f5b858c134efd97508 | 4 |  |  | Task 4.2 is not done in tasks.md. Its command, mise run check, has exit code 0 in verification-runs.txt, so only the box is open. |
| R-16 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/repo_config.rs",624] | resolved | resolved in round 5 from fixed ff72a5acea80ad80729831c102f484cc76bb3fa1 | 4 |  |  | hooks_call_the_tasks holds the text of the condition and of pushDiff, but not the function pathspecs, which turns the two lists into the paths that git compares. If pathspecs drops a path, for example with `paths.take(1).map(`, a push of only guides/client.md skips the check, and every test still passes. one_path_list_decides_the_skip reads the lists only, not their use. |
| R-17 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The ruleset names the aggregate check"] | resolved | resolved in round 5 from fixed e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'The ruleset names the aggregate check' has no verification run |
| R-18 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The build task builds and places the binary"] | resolved | resolved in round 5 from fixed e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'The build task builds and places the binary' has no verification run |
| R-19 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A failed step keeps the older file"] | resolved | resolved in round 5 from fixed e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'A failed step keeps the older file' has no verification run |
| R-20 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"An unchanged build stays in place"] | resolved | resolved in round 5 from fixed e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'An unchanged build stays in place' has no verification run |
| R-21 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A change places a new build"] | resolved | resolved in round 5 from fixed e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'A change places a new build' has no verification run |
| R-22 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A checksum that fails stops the task"] | resolved | resolved in round 5 from fixed e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'A checksum that fails stops the task' has no verification run |
| R-23 | 4 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A failed write of the stamp"] | resolved | resolved in round 5 from fixed e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'A failed write of the stamp' has no verification run |
| R-24 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The push hook skips the Rust check for a push that cannot break it"] | resolved | resolved in round 5 from fixed ff72a5acea80ad80729831c102f484cc76bb3fa1 | 4 |  |  | the requirement 'The push hook skips the Rust check for a push that cannot break it' is PARTIAL: The code holds. The only test of the scenario "The condition asks git for the pushed changes" does not read the function pathspecs, so a pathspecs that drops a read path skips the check for that page and fails no test (ver-1). |
| R-25 | 4 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Hooks call the tasks"] | resolved | resolved in round 6 from fixed 23bf7baa49c6ae2c3ce983fe1b8c9980feab2e21 | 5 |  |  | the requirement 'Hooks call the tasks' is PARTIAL: Two parts do not hold. First, the sentence "the `docs:check` task if the push changes `docs/` or `architecture/`" is wrong for a push that only deletes a page: the glob of the step docs gets no deleted file, so the task does not run (ver-2). Second, no test and no verification run reads the plan of the scenario "The explicit hook keeps the top-level steps". Add `hk run pre-commit --all --plan --json` with a check of fmt, specs, audit and secrets to the verification runs. |
| R-26 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: Hooks call the tasks"],"and the `docs:check` task if it adds or edits a file in `docs/` or `architecture/`"] | resolved | resolved in round 6 from fixed 23bf7baa49c6ae2c3ce983fe1b8c9980feab2e21 | 5 |  | severity? should-fix 0.84 | The modified requirement says that the hook before a push calls docs:check if the push adds or edits a file in docs/ or architecture/. The step docs has only a glob, and hk gives a glob no binary file by default. So a push that only edits docs/public/social.png does not run docs:check, although its brand check reads that picture. The change records this gap of a glob for the step check, but not for the step docs. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .config/wt.toml | 1b4660c2447f076af92728ee4df3eb714bf3178a | sha256:7d17eb5ba4da5130155d0fc80cbfb055356121bc1870a59c5a8e6920d1b96b66 |
| .github/workflows/ci.yml | 0d7324c1d8393d0a1514f31bb696753a0d6c7642 | sha256:2d8033ff617d99531c73c94dc114480f5450451810431533ea272d285bf589c4 |
| crates/mu-cli/tests/repo_config.rs | c189374c4d9a015b61c00dc1da949a09afdf729b | sha256:3e115655c4e4a621bff2f26f7d1d50c286f773bc34477a1f9d70543a1a77666f |
| docs/src/content/docs/contributing/build.md | 3bd9760a1a931283f41bc36268c8c41afcf6244f | sha256:08081eef580599e1884641fed94454ca2401a26aacd1d8c64108a1e3ab71953f |
| hk.pkl | 339163876ba613de08e07bb30ed78171475c0bac | sha256:289694318224111a89934fdfeb01d844b3dff59415b96acdf4dd166ae57f63e8 |
| openspec/changes/skip-unaffected-checks/.openspec.yaml | 002ef433a85ff7eeb3749f533a5d7320124f928c |  |
| openspec/changes/skip-unaffected-checks/clarify.md | 41ffb1d2e22ae4a0538f551ee0f7cb6a8bc0b8a4 |  |
| openspec/changes/skip-unaffected-checks/design.md | 491434c4f92020accdb73687370654a83619c7e1 |  |
| openspec/changes/skip-unaffected-checks/proposal.md | 6fe3f00023f246f896c342fe77ae8fd31aff0db5 |  |
| openspec/changes/skip-unaffected-checks/specs/developer-workflow/spec.md | 2f3c52bdb0693169be709bb4571569fa36c89e9f |  |
| openspec/changes/skip-unaffected-checks/tasks.md | sha256:8af1e2122958739b9a2a693c20b1b9027790024e51cfbf0475803edb6eaced6e |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-17)

Verdict approve at head e22cd31c7c5526e33c8df8a4dc5ebebd4f3bb17c.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
