---
verdict: approve
phase: plan
reviewed_at: 2026-12-17T14:58:00+00:00
head: e22cd31c7c5526e33c8df8a4dc5ebebd4f3bb17c
round: 3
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

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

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
| openspec/changes/skip-unaffected-checks/design.md | 34b9f55e3b6b5c1fec56b124f6c1ead8cb4917a6 |  |
| openspec/changes/skip-unaffected-checks/proposal.md | 7afff3e9060ed3301c6c682cdf1d5676f11b1fef |  |
| openspec/changes/skip-unaffected-checks/specs/developer-workflow/spec.md | c3d8ed779da066527aa8aa09a56bf79f0f0beccf |  |
| openspec/changes/skip-unaffected-checks/tasks.md | sha256:01a3d2c6e4cf0d1c67c2db7793303f1c9ed8502266861bff94ccd8989c36822a |  |
