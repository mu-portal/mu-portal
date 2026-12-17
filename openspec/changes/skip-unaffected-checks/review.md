---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-17T14:46:57+00:00
head: a5bb58aa6f9d79660c3c71d7570e5214fa25184f
round: 2
next_id: 13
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
| #467: A pull request that changes only OpenSpec files or documentation passes `ci-ok` with no full Rust build. | goal | One list of paths decides the skip of the Rust check; CI skips the Rust job for a change that cannot break it; The main branch requires the checks |
| #592: A push that changes only files under `openspec/changes/` and `openspec/specs/` does not run `mise run check`, and each other push still runs it. | goal | The push hook skips the Rust check for a push that cannot break it; Hooks call the tasks |
| The page `contributing/build.md` states the rule. | goal | task 3.1 |
| Give a new worktree a warm build: the page states how a new worktree gets a warm build, or the issue records why no option was taken. | goal | task 3.1 |
| `ci-ok` must always run. If a job fails, `ci-ok` must fail. If the step that decides what to skip fails, `ci-ok` must fail too. | goal | The main branch requires the checks |
| If the decision was to skip `rust`, `ci-ok` must accept that skip. It must refuse each other skip of `rust`. | goal | The main branch requires the checks |
| A change of a file that a test reads must still run that test. State in the plan how a new test that reads another file stays covered. | goal | One list of paths decides the skip of the Rust check; The Rust job has no skipped file |
| If the decision is uncertain, run the full check. | goal | CI skips the Rust job for a change that cannot break it; The push hook skips the Rust check for a push that cannot break it |
| A new CI job, `affected`, decides if a pull request can break the Rust check. If it cannot, CI skips the job `rust` on Linux and on macOS. | what-changes | CI skips the Rust job for a change that cannot break it |
| `ci-ok` accepts a skip of `rust` only if the job `affected` decided it. If `affected` fails, `ci-ok` fails. | what-changes | The main branch requires the checks |
| A push to `main` always runs the job `rust`. | what-changes | CI skips the Rust job for a change that cannot break it |
| The step `check` of the hook before a push does not run for a push that cannot break the Rust check. | what-changes | The push hook skips the Rust check for a push that cannot break it; Hooks call the tasks |
| CI and the hook use one list of paths. The list has two parts, the skipped paths and the read paths. A test compares the copies of the list. | what-changes | One list of paths decides the skip of the Rust check |
| The job `rust` checks out the repository without the skipped paths. So a new test that reads a skipped file fails in CI, in the pull request that adds the test. | what-changes | The Rust job has no skipped file |
| The page `contributing/build.md` states the rule, the list, and what to do when a new test reads a skipped file. It also says how a new worktree gets its first build. | what-changes | task 3.1 |
| These paths are skipped: `openspec/changes/**`, `openspec/specs/**`, `architecture/**` and `docs/**`. | what-changes | One list of paths decides the skip of the Rust check |
| These paths run the full check, although they are under `docs/`, because a Rust test reads them: `docs/src/content/docs/decisions/**`, `docs/src/content/docs/guides/client.md` and `docs/src/content/docs/contributing/spikes.md`. | what-changes | One list of paths decides the skip of the Rust check |
| Each other path runs the full check. Examples are `openspec/config.yaml`, `README.md`, `.agents/**`, `mise.toml` and each workflow. | what-changes | CI skips the Rust job for a change that cannot break it; The push hook skips the Rust check for a push that cannot break it |
| A pull request with 3,000 changed files or more runs the full check, because GitHub lists no more than 3,000. | what-changes | CI skips the Rust job for a change that cannot break it |
| A push of two or more branches or tags at once runs the full check. | what-changes | The push hook skips the Rust check for a push that cannot break it |
| A skipped `rust` job shows as one skipped check in the pull request, and not as one for each system. | what-changes | CI skips the Rust job for a change that cannot break it |
| Each run of CI has one job more. The job `rust` starts after it. | what-changes | CI skips the Rust job for a change that cannot break it; The main branch requires the checks |
| #592 names only the two OpenSpec directories for the hook. The hook gets the list of CI, so that one rule holds in both places. | what-changes | One list of paths decides the skip of the Rust check |
| #592 asks for a warm build of a new worktree. This change adds no tool and no copy for it. Design D8 gives the state of the measurements and the reason. | what-changes | task 3.1 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-3 | plan-approach | blocker | in-change | D3 gives the job rust an if, but the scenario "CI runs the build task" of the existing requirement "One task builds mu for use" says that the job has no if. The delta does not modify that requirement. The test ci_runs_the_build_task reads the real ci.yml and reports a gap for a job with an if, and no task changes it. So the specs contradict each other and mise run check fails. | specs/developer-workflow/spec.md > Scenario: The job rust follows the decision — "it needs the job `affected`, and its condition is that the output is not false" | Add "One task builds mu for use" to the MODIFIED requirements, with a scenario that permits only the condition of D3 on the job and still no if on the step. Add its row to the requirement map. Add to task 1.2 the change of build_job_gaps and ci_runs_the_build_task: the job takes the condition of D3 and no other, and no continue-on-error. |  |  | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | The condition of D7 uses three dots, so git compares the merge base with the new end, not the two ends of the push. A force push that drops a Rust commit from the remote branch, and keeps or adds only skipped files, shows no Rust file. The hook then skips the check, although the push changes or deletes a Rust file on the remote branch. | specs/developer-workflow/spec.md > Scenario: The condition asks git for the pushed changes — "its condition compares the two ends of the push with git, with no detection of renames" | For a push to a ref that the remote has, compare from and to directly, with two arguments or two dots. Keep the three dots only for a new ref, where hk gives the default branch as from_ref. Add the force push that drops a Rust commit to the table of D7 and to the trial of task 2.3. |  |  | unmet-requirement |
| R-5 | plan-edges | blocker | in-change | The `hk.pkl` text of D7 does not load: `read` is a keyword of Pkl. A run with hk 2.16.0 stops with "Keyword `read` is not allowed here.", so every hook fails and each push is refused. | design.md > D7: A condition in `hk.pkl` asks git — "local read = List(" | Rename the list in D7, for example to `readPaths`, and use that name in tasks 2.1 and 2.2. `mise run hooks:check` loads the file, so add it to the verification of task 2.1. |  |  | wrong-behaviour |
| R-6 | plan-edges | blocker | in-change | A forced push that drops a pushed Rust commit skips the check. `<from>...<to>` compares with the merge base, which is then the new tip, so the diff is empty. A trial with hk 2.16.0 skipped the step, and a diff of the two commits showed the Rust file. | specs/developer-workflow/spec.md > Requirement: The push hook skips the Rust check for a push that cannot break it — "WHEN each file that a push adds, changes, moves or deletes is under a skipped path and under no read path, the hook befo" | In D7, compare the two commits directly (two dots) when the remote commit in `hook_stdin` is not all zeros, and keep the merge base for a new ref. Add a negative case with three dots only to `hooks_call_the_tasks` in task 2.1, and add the forced push to the table of D7 and to task 2.3. |  |  | unmet-requirement |
| R-7 | plan-edges | blocker | in-change | A new test that lists a directory under a skipped path passes in the job `rust`. The read paths keep `docs/src/content/docs/`, `guides/` and `contributing/` in the sparse checkout, so the test sees `client.md` or `spikes.md` only and reports nothing. The job on `main` has the same checkout, so no CI run reads the other pages. | specs/developer-workflow/spec.md > Requirement: The Rust job has no skipped file — "So a Rust test that reads a skipped file fails in that job." | Limit the sentence of the requirement and of D6 to a test that opens a skipped file by its path. List the directory case under `## Not covered`, and say in the comment of task 1.1 and on the page of task 3.1 that a test that lists a directory under a skipped path adds that directory to the read paths. |  | severity? should-fix 0.65 | unmet-requirement |
| R-8 | plan-approach | should-fix | in-change | D8 rejects the copy of target/ because it is configuration of a machine. The documentation of worktrunk says that a project file, .config/wt.toml, is checked into the repository and holds such hooks. The second fact of D8 is about sccache alone. So no valid reason is left against the copy, and the owner decides about the warm build on a wrong one. | design.md > D8: No tool for the warm build of a new worktree in this change — "Both are configuration of a machine." | Say in D8 that a project hook in the repository can run the copy. Then give the true reason against it, such as its measured time or that it helps only users of worktrunk, or propose it. Say that the second fact is about sccache only. |  |  | unmet-requirement |
| R-9 | plan-edges | should-fix | in-change | I4 names `hooks_call_the_tasks` as its test, but task 2.1 plans no case for a commit that git cannot compare. A condition that reads the output of `git diff --name-only` gets no text on an error, skips the check, and matches none of the five planned cases. | design.md > Invariants — "I4: The step `check` runs if git cannot compare the commits" | Add to `hooks_call_the_tasks` in task 2.1 the negative case of a condition that decides by the output of git and not by `!exec_ok` on `git diff --quiet`. |  |  | false-test |
| R-10 | plan-edges | should-fix | in-change | No planned case of the hook has a condition that leaves out the comparison of the read paths. `one_path_list_decides_the_skip` compares the lists, so a list in `hk.pkl` that the condition does not use passes it, and a push of only `guides/client.md` then skips its test. | specs/developer-workflow/spec.md > Scenario: The condition asks git for the pushed changes — "that no file under the read paths changed" | In task 2.1, say that `hook_gaps` needs both comparisons of D7, and add one negative case for a condition without the comparison of the read paths. |  |  | false-test |
| R-11 | plan-edges | should-fix | in-change | The planned case is an output with no limit at all. An output with `> 3000` gives false for exactly 3,000 files, and no planned case holds that edge. | specs/developer-workflow/spec.md > Scenario: The decision is to run unless the answer is no — "a pull request with 3,000 changed files or more gives true" | Add an output with `changed_files > 3000` to the negative cases of `ci_skips_rust_by_the_decision_only` in task 1.2. |  |  | false-test |
| R-12 | plan-edges | should-fix | in-change | No planned case of `ci_skips_rust_by_the_decision_only` has an output that reads only one of the two answers. An output that reads only `other` skips `rust` for a change of only a read path such as `guides/client.md`. | specs/developer-workflow/spec.md > Scenario: The decision is to run unless the answer is no — "false for a file under the read paths" | Add to task 1.2 the negative cases of an output without the answer `read` and of an output without the answer `other`. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 97368785b037b631bff46783ef1157ba9737a318 | ddfd501d4741b65f5e8b548fc5922d6c10bf0bdbd84a7987ef4c6cda47e106f8 | c1a85b92d666 | changes-requested | 2 | 0 | 0 | 0 |  |
| 2 | plan | pass | a5bb58aa6f9d79660c3c71d7570e5214fa25184f | 5b6de59511ae88a42db9028ccc2d9e26173d4c44e1806b352ef367a7fc0e0547 | 4aced66d48ae | changes-requested | 10 | 0 | 0 | 2 | The owner asked for a review of the plan, and round 1 stopped at the spec check before an agent ran. |

## Judge

judge: 20 questions, 0.001 USD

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

- plan-approach: D8 leaves two of its three measurements open, and no task does them. Task 3.2 writes the measurements into the issue, so they must exist before that task.
- plan-approach: D5 says that a skip on main saves about 6 minutes of a runner. The proposal gives 7 minutes on Linux and 9.5 minutes on macOS for the two rust jobs, so the saving that the owner reads is too low. The other reasons of D5 hold.
- plan-approach: The table of readers in the Context of design.md leaves out tests/client_task.rs and tests/support/mod.rs, which also read mise.toml. This changes nothing, because mise.toml is not on the list of skipped paths.
- plan-approach: A new search of crates/ found no reader of a skipped path past the three read paths of D1. The quantifier some-with-excludes, the handling of renames and the empty answer of D2, and the first range of D7, agree with the sources of paths-filter 4.0.3 and hk 2.16.0.
- plan-approach: The limit of the goal to prefer an existing tool and to pin an action by its commit is a limit on the plan, so it has no intent entry. D2 and task 1.1 hold it.
- plan-approach: The part "Not in this change" of the proposal has no intent entries, because it asks for nothing.
- plan-edges: I1: The three copies of the list hold the same skipped paths and the same read paths \| enforced at crates/mu-cli/tests/repo_config.rs \| boundary test one_path_list_decides_the_skip, one path more and one path less in each place
- plan-edges: I2: The output of `affected` is false only for a pull request with two false answers and fewer than 3,000 files \| enforced at .github/workflows/ci.yml \| boundary test ci_skips_rust_by_the_decision_only, without the edge of 3,000 and without a missing answer name (ped-6, ped-7)
- plan-edges: I3: `ci-ok` accepts a skip of `rust` only if the output is false, and no skip and no failure of `affected` \| enforced at .github/workflows/ci.yml \| boundary test ci_ok_covers_every_job, sufficient
- plan-edges: I4: The step `check` runs if git cannot compare the commits or the push has more than one ref \| enforced at hk.pkl \| boundary test hooks_call_the_tasks, two refs only (ped-4)
- plan-edges: I5: The hook calls `check` for each push that changes a file outside the skipped paths \| enforced at hk.pkl, not for a forced push that drops a commit (ped-2) \| boundary test none for that push
- plan-edges: I6: A Rust test that reads a skipped file fails in the job `rust` \| enforced at the sparse checkout, not for a test that lists a directory (ped-3) \| boundary test none
- plan-edges: Probe of the sparse patterns of D6 in a scratch clone: all 584 files outside the skipped directories, the 33 decision pages, client.md and spikes.md are present, and no other skipped file is.
- plan-edges: Probe of a D7 condition with hk 2.16.0 and a renamed list: a new branch with docs only skips, a Rust change runs, client.md runs, and a forced push that drops a Rust commit skips.
- plan-edges: Read of dorny/paths-filter at the pinned commit: it matches dot files, it counts a renamed file as one added and one deleted file, and `some-with-excludes` exists. The quantifier `every` makes `read` always false, so the positive assertion on the quantifier in task 1.2 matters.
- plan-edges: The modified requirements drop no scenario of the current spec.
- plan-fit: The path list exists in three copies (ci.yml filter and sparse-checkout, hk.pkl). Design D9 and invariant I1 name a test in repo_config.rs that compares them, so the drift is guarded and no finding is raised.
- plan-fit: D2 and D4 reuse dorny/paths-filter and the existing alls-green step. D3 states reasons against paths-ignore, tj-actions/changed-files and a git diff script. The Reuse rows match existing tests in repo_config.rs.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"validate specs/developer-workflow/spec.md - WARNING: MODIFIED \\"Hooks call the tasks\\": Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into sep"] | resolved | resolved in round 2 from fixed 1a317bcd3f6399ef58de85e48b16c4a5c6bbbe87 | 1 |  |  | spec_check.py: validate specs/developer-workflow/spec.md - WARNING: MODIFIED "Hooks call the tasks": Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior. |
| R-2 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"citation design.md `dorny/paths-filter` ## Reuse cites a path that does not exist; mark it (new) or (removed)"] | resolved | resolved in round 2 from fixed 1a317bcd3f6399ef58de85e48b16c4a5c6bbbe87 | 1 |  |  | spec_check.py: citation design.md `dorny/paths-filter` ## Reuse cites a path that does not exist; mark it (new) or (removed) |
| R-3 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: The job rust follows the decision"],"it needs the job `affected`, and its condition is that the output is not false"] | fixed | 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | D3 gives the job rust an if, but the scenario "CI runs the build task" of the existing requirement "One task builds mu for use" says that the job has no if. The delta does not modify that requirement. The test ci_runs_the_build_task reads the real ci.yml and reports a gap for a job with an if, and no task changes it. So the specs contradict each other and mise run check fails. |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: The condition asks git for the pushed changes"],"its condition compares the two ends of the push with git, with no detection of renames"] | fixed | 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | The condition of D7 uses three dots, so git compares the merge base with the new end, not the two ends of the push. A force push that drops a Rust commit from the remote branch, and keeps or adds only skipped files, shows no Rust file. The hook then skips the check, although the push changes or deletes a Rust file on the remote branch. |
| R-5 | 2 | 2 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","D7: A condition in `hk.pkl` asks git"],"local read = List("] | fixed | 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | The `hk.pkl` text of D7 does not load: `read` is a keyword of Pkl. A run with hk 2.16.0 stops with "Keyword `read` is not allowed here.", so every hook fails and each push is refused. |
| R-6 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The push hook skips the Rust check for a push that cannot break it"],"WHEN each file that a push adds, changes, moves or deletes is under a skipped path and under no read path, the hook before a push SHALL NOT call the `check` task. For each other push"] | fixed | 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | A forced push that drops a pushed Rust commit skips the check. `<from>...<to>` compares with the merge base, which is then the new tip, so the diff is empty. A trial with hk 2.16.0 skipped the step, and a diff of the two commits showed the Rust file. |
| R-7 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The Rust job has no skipped file"],"So a Rust test that reads a skipped file fails in that job."] | fixed | 4133086b278b45158173dabedccd245506d52b28 | 2 |  | severity? should-fix 0.65 | A new test that lists a directory under a skipped path passes in the job `rust`. The read paths keep `docs/src/content/docs/`, `guides/` and `contributing/` in the sparse checkout, so the test sees `client.md` or `spikes.md` only and reports nothing. The job on `main` has the same checkout, so no CI run reads the other pages. |
| R-8 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D8: No tool for the warm build of a new worktree in this change"],"Both are configuration of a machine."] | fixed | 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | D8 rejects the copy of target/ because it is configuration of a machine. The documentation of worktrunk says that a project file, .config/wt.toml, is checked into the repository and holds such hooks. The second fact of D8 is about sccache alone. So no valid reason is left against the copy, and the owner decides about the warm build on a wrong one. |
| R-9 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: The step `check` runs if git cannot compare the commits"] | fixed | 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | I4 names `hooks_call_the_tasks` as its test, but task 2.1 plans no case for a commit that git cannot compare. A condition that reads the output of `git diff --name-only` gets no text on an error, skips the check, and matches none of the five planned cases. |
| R-10 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: The condition asks git for the pushed changes"],"that no file under the read paths changed"] | fixed | 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | No planned case of the hook has a condition that leaves out the comparison of the read paths. `one_path_list_decides_the_skip` compares the lists, so a list in `hk.pkl` that the condition does not use passes it, and a push of only `guides/client.md` then skips its test. |
| R-11 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: The decision is to run unless the answer is no"],"a pull request with 3,000 changed files or more gives true"] | fixed | 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | The planned case is an output with no limit at all. An output with `> 3000` gives false for exactly 3,000 files, and no planned case holds that edge. |
| R-12 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: The decision is to run unless the answer is no"],"false for a file under the read paths"] | fixed | 4133086b278b45158173dabedccd245506d52b28 | 2 |  |  | No planned case of `ci_skips_rust_by_the_decision_only` has an output that reads only one of the two answers. An output that reads only `other` skips `rust` for a change of only a read path such as `guides/client.md`. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/skip-unaffected-checks/.openspec.yaml | 002ef433a85ff7eeb3749f533a5d7320124f928c |  |
| openspec/changes/skip-unaffected-checks/clarify.md | 41ffb1d2e22ae4a0538f551ee0f7cb6a8bc0b8a4 |  |
| openspec/changes/skip-unaffected-checks/design.md | 29327ad6083780cee87f59d06f5bc482a0f64430 |  |
| openspec/changes/skip-unaffected-checks/proposal.md | 75cb5e29c470a6d61f7d803186462398163ef49e |  |
| openspec/changes/skip-unaffected-checks/specs/developer-workflow/spec.md | 4a5aa5e148e68c77153f38d27e62eb0abff28f91 |  |
| openspec/changes/skip-unaffected-checks/tasks.md | sha256:9777d2614451a808075dc07de289e14aa55d66c14b4eaa6cf88e4bb4a5e0de34 |  |
