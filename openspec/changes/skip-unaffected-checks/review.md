---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-17T15:16:05+00:00
head: e07b55ab538f58ff285690ecc09e70aadcb6f72a
round: 4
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
| R-13 | verify | blocker | in-change | The modified requirement says that the hook before a push calls docs:check if the push changes docs/ or architecture/. The step docs has a glob, and hk gives that glob no deleted file, so a push that only deletes a page does not call the task. proposal.md leaves this step out of the change, but the delta spec still states the rule with no exception, and Not covered of design.md does not list the input. | specs/developer-workflow/spec.md > Requirement: Hooks call the tasks — "and the `docs:check` task if the push changes `docs/` or `architecture/`" | Keep the step docs as it is, as the proposal says. Make the spec agree: say in the requirement that the push adds or changes a file under docs/ or architecture/, or list a push that only deletes such files under Not covered of design.md. |  | severity? should-fix 0.76 | unmet-requirement |
| R-14 | verify | blocker | in-change | Task 4.1 is not done. No run on GitHub yet shows that a change of only OpenSpec files skips rust and passes ci-ok, and that a Rust change runs rust. | tasks.md > 4. The proof and the checks — "- [ ] 4.1 Open the pull request of the change. Then open two draft pull requests whose base is the branch of the change" | Open the pull request and the two drafts, record the results and the time of the job affected, close the drafts, and tick task 4.1. |  |  | unmet-requirement |
| R-15 | verify | blocker | in-change | Task 4.2 is not done in tasks.md. Its command, mise run check, has exit code 0 in verification-runs.txt, so only the box is open. | tasks.md > 4. The proof and the checks — "- [ ] 4.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none" | Run mise run check again after the fixes of this review, and tick task 4.2 when it exits with 0. |  |  | unmet-requirement |
| R-24 | verify | blocker | in-change | the requirement 'The push hook skips the Rust check for a push that cannot break it' is PARTIAL: The code holds. The only test of the scenario "The condition asks git for the pushed changes" does not read the function pathspecs, so a pathspecs that drops a read path skips the check for that page and fails no test (ver-1). | review > requirement — "The push hook skips the Rust check for a push that cannot break it" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-25 | verify | blocker | in-change | the requirement 'Hooks call the tasks' is PARTIAL: Two parts do not hold. First, the sentence "the `docs:check` task if the push changes `docs/` or `architecture/`" is wrong for a push that only deletes a page: the glob of the step docs gets no deleted file, so the task does not run (ver-2). Second, no test and no verification run reads the plan of the scenario "The explicit hook keeps the top-level steps". Add `hk run pre-commit --all --plan --json` with a check of fmt, specs, audit and secrets to the verification runs. | review > requirement — "Hooks call the tasks" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-16 | verify | should-fix | in-change | hooks_call_the_tasks holds the text of the condition and of pushDiff, but not the function pathspecs, which turns the two lists into the paths that git compares. If pathspecs drops a path, for example with `paths.take(1).map(`, a push of only guides/client.md skips the check, and every test still passes. one_path_list_decides_the_skip reads the lists only, not their use. | crates/mu-cli/tests/repo_config.rs:624 — "if condition != Some(PUSH_CONDITION)" | In hook_gaps, compare the text of the function pathspecs with a constant, as for pushDiff. Add the function to the steps text of the test, and add a negative case to hooks_call_the_tasks in which pathspecs drops a path. |  |  | false-test |
| R-17 | verify | should-fix | in-change | covered row 'The ruleset names the aggregate check' has no verification run | review > not-run — "The ruleset names the aggregate check" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-18 | verify | should-fix | in-change | covered row 'The build task builds and places the binary' has no verification run | review > not-run — "The build task builds and places the binary" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-19 | verify | should-fix | in-change | covered row 'A failed step keeps the older file' has no verification run | review > not-run — "A failed step keeps the older file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-20 | verify | should-fix | in-change | covered row 'An unchanged build stays in place' has no verification run | review > not-run — "An unchanged build stays in place" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-21 | verify | should-fix | in-change | covered row 'A change places a new build' has no verification run | review > not-run — "A change places a new build" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-22 | verify | should-fix | in-change | covered row 'A checksum that fails stops the task' has no verification run | review > not-run — "A checksum that fails stops the task" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-23 | verify | should-fix | in-change | covered row 'A failed write of the stamp' has no verification run | review > not-run — "A failed write of the stamp" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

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

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One list of paths decides the skip of the Rust check | MET | hk.pkl:7 — "local skippedPaths = List("openspec/changes/**", "openspec/specs/**", "architecture/**", "docs/**")"; .github/workflows/ci.yml:41 — "- '!openspec/changes/**'"; crates/mu-cli/tests/repo_config.rs:1315 — "assert_eq!(path_list_gaps(&ci, &hk), none);" |  | 4 |
| CI skips the Rust job for a change that cannot break it | MET | .github/workflows/ci.yml:27 — "${{ steps.filter.outputs.other != 'false'"; .github/workflows/ci.yml:53 — "if: needs.affected.outputs.rust != 'false'"; crates/mu-cli/tests/repo_config.rs:1390 — "assert_eq!(decision_gaps(&ci), none);" |  | 4 |
| The Rust job has no skipped file | MET | .github/workflows/ci.yml:65 — "sparse-checkout-cone-mode: false"; .github/workflows/ci.yml:71 — "!docs/**"; crates/mu-cli/tests/repo_config.rs:1370 — "assert_eq!(path_list_gaps(&ci.replace(from, to), &hk), [gap], "{case}");" |  | 4 |
| The push hook skips the Rust check for a push that cannot break it | PARTIAL | hk.pkl:72 — "step_condition ="; hk.pkl:13 — "local function pathspecs(magic: String, paths: List<String>): String ="; crates/mu-cli/tests/repo_config.rs:1166 — "assert_eq!(hook_gaps(&repo_file("hk.pkl")), none);" | The code holds. The only test of the scenario "The condition asks git for the pushed changes" does not read the function pathspecs, so a pathspecs that drops a read path skips the check for that page and fails no test (ver-1). | 4 |
| Hooks call the tasks | PARTIAL | hk.pkl:79 — "glob = List("docs/**", "architecture/**")"; hk.pkl:58 — "["secrets"] = (Builtins.gitleaks) { scan = "staged" }"; crates/mu-cli/tests/repo_config.rs:1268 — "assert_eq!(hook_gaps(&pkl(&steps, &hooks)), [gap], "{case}");" | Two parts do not hold. First, the sentence "the `docs:check` task if the push changes `docs/` or `architecture/`" is wrong for a push that only deletes a page: the glob of the step docs gets no deleted file, so the task does not run (ver-2). Second, no test and no verification run reads the plan of the scenario "The explicit hook keeps the top-level steps". Add `hk run pre-commit --all --plan --json` with a check of fmt, specs, audit and secrets to the verification runs. | 4 |
| The main branch requires the checks | MET | .github/workflows/ci.yml:123 — "needs: [affected, rust, docs, hooks, commits]"; .github/workflows/ci.yml:131 — "allowed-skips: commits${{ needs.affected.outputs.rust == 'false' && ', rust' \|\| '' }}"; crates/mu-cli/tests/repo_config.rs:1625 — "assert_eq!(aggregate_gaps(&changed), [other_skips], "{case}");"; crates/mu-cli/tests/repo_config.rs:1535 — "assert!(ruleset_requires_aggregate(" |  | 4 |
| One task builds mu for use | MET | .github/workflows/ci.yml:78 — "- run: mise run build"; mise.toml:76 — "mv -f "$new/mu" target/local/mu"; crates/mu-cli/tests/repo_config.rs:1104 — "assert_eq!(build_job_gaps(&job_with(&decided)), none);"; crates/mu-cli/tests/build_task.rs:107 — "assert_eq!(workspace.placed(), "new signed");" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The copies of the list are equal | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 4 |
| A copy with another path fails | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 4 |
| The decision is to run unless the answer is no | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 4 |
| A push to main runs the job | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 4 |
| The job rust follows the decision | crates/mu-cli/tests/repo_config.rs: ci_skips_rust_by_the_decision_only | covered | pass | 4 |
| The checkout leaves the skipped paths out | crates/mu-cli/tests/repo_config.rs: one_path_list_decides_the_skip | covered | pass | 4 |
| The condition asks git for the pushed changes | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | partial | pass | 4 |
| A push of two refs | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 4 |
| A forced push that drops a commit | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 4 |
| A weaker condition fails | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 4 |
| A file filter in place of the condition fails | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 4 |
| The hook file wires the tasks | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 4 |
| The hook file wires the new checks | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 4 |
| A scan or a docs check in the wrong place fails | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 4 |
| The explicit hook keeps the top-level steps | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | partial | pass | 4 |
| The ruleset names the aggregate check | crates/mu-cli/tests/repo_config.rs: ruleset_requires_ci_ok | covered | not-run | 4 |
| The aggregate check covers every job | crates/mu-cli/tests/repo_config.rs: ci_ok_covers_every_job | covered | pass | 4 |
| The aggregate check accepts a decided skip only | crates/mu-cli/tests/repo_config.rs: ci_ok_covers_every_job | covered | pass | 4 |
| A skip of rust with no decision fails | crates/mu-cli/tests/repo_config.rs: ci_ok_covers_every_job | covered | pass | 4 |
| The build task builds and places the binary | crates/mu-cli/tests/build_task.rs: build_task_builds_signs_and_places_mu, build_task_places_the_mu_that_cargo_built | covered | not-run | 4 |
| A failed step keeps the older file | crates/mu-cli/tests/build_task.rs: build_task_keeps_the_older_mu_after_a_failure | covered | not-run | 4 |
| CI runs the build task | crates/mu-cli/tests/repo_config.rs: ci_runs_the_build_task | covered | pass | 4 |
| An unchanged build stays in place | crates/mu-cli/tests/build_task.rs: build_task_leaves_an_unchanged_build | covered | not-run | 4 |
| A change places a new build | crates/mu-cli/tests/build_task.rs: build_task_places_a_changed_build | covered | not-run | 4 |
| A checksum that fails stops the task | crates/mu-cli/tests/build_task.rs: build_task_stops_on_a_failed_checksum | covered | not-run | 4 |
| A failed write of the stamp | crates/mu-cli/tests/build_task.rs: build_task_warns_on_a_failed_stamp | covered | not-run | 4 |

### Not run

- The ruleset names the aggregate check: no verification run names this row
- The build task builds and places the binary: no verification run names build_task_builds_signs_and_places_mu
- A failed step keeps the older file: no verification run names this row
- An unchanged build stays in place: no verification run names this row
- A change places a new build: no verification run names this row
- A checksum that fails stops the task: no verification run names this row
- A failed write of the stamp: no verification run names this row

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
- exit 0: `mise run check`

## Dropped

None.

## Lens notes

- verify: Tasks 4.1 and 4.2 are in the final task group. The apply guidance of openspec/config.yaml puts this review before that group, and the pull request after the review. The rule of this agent still makes each open task outside a Post-merge group a finding, so the operator decides if ver-3 and ver-4 hold the change here.
- verify: The fixed rows R-3 to R-12 of prior.json are gone at head: the delta modifies the build requirement, the range has two dots for a known branch, the Pkl names are not keywords, the requirement on the checkout speaks of files opened by their path, D8 has its new reasons, and each missing negative case is in the tests.
- verify: The read check of task 3.1 holds: docs/src/content/docs/contributing/build.md states the skipped paths and the read paths, the step for a test that reads a skipped file, and the copy of the build through worktrunk.
- verify: The tests in repo_config.rs read ci.yml and hk.pkl as text. These two files are the behavior that this change ships, and openspec/config.yaml says that a test covers the configuration of the project, so this is no not-our-code finding.
- verify: The behavior of dorny/paths-filter 4.0.3, hk and worktrunk rests on the trials and the sources that design.md names. This review did not read the source of those tools.
- verify: The case of a failed copy in build_task_keeps_the_older_mu_after_a_failure has no built file, so the checksum fails before cp runs. This script and this test are older than the change.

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
| R-13 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: Hooks call the tasks"],"and the `docs:check` task if the push changes `docs/` or `architecture/`"] | fixed | ff72a5acea80ad80729831c102f484cc76bb3fa1 | 4 |  | severity? should-fix 0.76 | The modified requirement says that the hook before a push calls docs:check if the push changes docs/ or architecture/. The step docs has a glob, and hk gives that glob no deleted file, so a push that only deletes a page does not call the task. proposal.md leaves this step out of the change, but the delta spec still states the rule with no exception, and Not covered of design.md does not list the input. |
| R-14 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. The proof and the checks"],"- [ ] 4.1 Open the pull request of the change. Then open two draft pull requests whose base is the branch of the change"] | fixed | 019fea35f1a6df67548d44f5b858c134efd97508 | 4 |  |  | Task 4.1 is not done. No run on GitHub yet shows that a change of only OpenSpec files skips rust and passes ci-ok, and that a Rust change runs rust. |
| R-15 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. The proof and the checks"],"- [ ] 4.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none"] | fixed | 019fea35f1a6df67548d44f5b858c134efd97508 | 4 |  |  | Task 4.2 is not done in tasks.md. Its command, mise run check, has exit code 0 in verification-runs.txt, so only the box is open. |
| R-16 | 4 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/repo_config.rs",624] | fixed | ff72a5acea80ad80729831c102f484cc76bb3fa1 | 4 |  |  | hooks_call_the_tasks holds the text of the condition and of pushDiff, but not the function pathspecs, which turns the two lists into the paths that git compares. If pathspecs drops a path, for example with `paths.take(1).map(`, a push of only guides/client.md skips the check, and every test still passes. one_path_list_decides_the_skip reads the lists only, not their use. |
| R-17 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The ruleset names the aggregate check"] | fixed | e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'The ruleset names the aggregate check' has no verification run |
| R-18 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The build task builds and places the binary"] | fixed | e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'The build task builds and places the binary' has no verification run |
| R-19 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A failed step keeps the older file"] | fixed | e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'A failed step keeps the older file' has no verification run |
| R-20 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"An unchanged build stays in place"] | fixed | e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'An unchanged build stays in place' has no verification run |
| R-21 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A change places a new build"] | fixed | e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'A change places a new build' has no verification run |
| R-22 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A checksum that fails stops the task"] | fixed | e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'A checksum that fails stops the task' has no verification run |
| R-23 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A failed write of the stamp"] | fixed | e1375c3800ca24a0a1e692ba06903d00c59a6a5d | 4 |  |  | covered row 'A failed write of the stamp' has no verification run |
| R-24 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The push hook skips the Rust check for a push that cannot break it"] | fixed | ff72a5acea80ad80729831c102f484cc76bb3fa1 | 4 |  |  | the requirement 'The push hook skips the Rust check for a push that cannot break it' is PARTIAL: The code holds. The only test of the scenario "The condition asks git for the pushed changes" does not read the function pathspecs, so a pathspecs that drops a read path skips the check for that page and fails no test (ver-1). |
| R-25 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Hooks call the tasks"] | fixed | ff72a5acea80ad80729831c102f484cc76bb3fa1 | 4 |  |  | the requirement 'Hooks call the tasks' is PARTIAL: Two parts do not hold. First, the sentence "the `docs:check` task if the push changes `docs/` or `architecture/`" is wrong for a push that only deletes a page: the glob of the step docs gets no deleted file, so the task does not run (ver-2). Second, no test and no verification run reads the plan of the scenario "The explicit hook keeps the top-level steps". Add `hk run pre-commit --all --plan --json` with a check of fmt, specs, audit and secrets to the verification runs. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .config/wt.toml | de8d6d7f7817f229f004ce2c59bf6d36c8d1f2c5 | sha256:73f7a9e92e69b83435b706f76c3446d518d0d5a383b37b54c953e1ca4b29cad2 |
| .github/workflows/ci.yml | 3f40367cee73aa5aef6c6f33a4aefc1bbda33f56 | sha256:28aad7fdad320b5937ea7a33fe75ea485268ae4a0922b5ac7d9927d412c6bbd6 |
| crates/mu-cli/tests/repo_config.rs | 8d0bc764330057e10ddb15747bc6ca605dddf45b | sha256:6596fcb7e15e61371ac32d1753074b481846a3e8fb074b695ebb42b279481456 |
| docs/src/content/docs/contributing/build.md | 197909f6161aace4026b6f71803a923c4064a6c0 | sha256:dbb5474ee8293ba1708b82310743e904143a8b845cb5ccab2dc607ef31264cbb |
| hk.pkl | a1afc85f13bf3ed5c222a3e9b0008e8f2e2337c0 | sha256:d2d76ae633a4aea8d650773dcf318b704285d4bba2dfcb523bd6df3714a042ba |
| openspec/changes/skip-unaffected-checks/.openspec.yaml | 002ef433a85ff7eeb3749f533a5d7320124f928c |  |
| openspec/changes/skip-unaffected-checks/clarify.md | 41ffb1d2e22ae4a0538f551ee0f7cb6a8bc0b8a4 |  |
| openspec/changes/skip-unaffected-checks/design.md | 7ba9655c21abbec7289dc42d1b2ba949eb332999 |  |
| openspec/changes/skip-unaffected-checks/proposal.md | d67bf1fc41be3cb7c7e77e693147178d833d20d5 |  |
| openspec/changes/skip-unaffected-checks/specs/developer-workflow/spec.md | c3d8ed779da066527aa8aa09a56bf79f0f0beccf |  |
| openspec/changes/skip-unaffected-checks/tasks.md | sha256:490cf1c368621f05eb1897214b7e19a3577a835ab63a9d5fb589cd098e8cb459 |  |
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
