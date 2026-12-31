---
verdict: approve
phase: plan
reviewed_at: 2026-12-31T15:11:37+00:00
head: 3f87e208ea61285133b8031e5e616ab3d3d2496d
round: 2
next_id: 8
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
| Move `test:slow-connect` into its own parallel job. | goal | CI runs the tasks |
| Coverage stays the same | goal | CI runs the tasks; One task builds mu for use; An edit reuses a passed Rust result; A doubt runs the Rust check |
| The run with a slow connect becomes an entry of its own in the matrix of the job `rust` in `.github/workflows/ci.yml`. It starts at the same time as the entry of each system, and it runs on Linux. | what-changes | CI runs the tasks; A doubt runs the Rust check |
| The entry of each system no longer runs `mise run test:slow-connect`. The Linux entry ends after `mise run build`. | what-changes | CI runs the tasks |
| The new entry runs neither `mise run check` nor `mise run build`. So these two steps get a condition that leaves out the new entry. | what-changes | CI runs the tasks; One task builds mu for use |
| The step and the task `ci:free-disk` go away, because no entry makes two builds. | what-changes | none |
| On a runner with no cache volume, only the entry of a system saves the Rust cache of GitHub. The new entry reads it. | what-changes | none |
| `scripts/earlier_rust.py` knows the new name of a skipped job `rust`. | what-changes | An edit reuses a passed Rust result |
| The page `docs/src/content/docs/contributing/build.md` states the new entry. | what-changes | task 3.1 |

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
| 1 | plan | pass | c4bcd4795ce4819171200b7f2a381683280981de | 85575b747694cff5e996c024ebdaa1fa6f9f4526c8ecbbd65f728c8a7fd1cde4 | 98b3e55364cf | changes-requested | 7 | 0 | 0 | 0 |  |
| 2 | plan | check | 3f87e208ea61285133b8031e5e616ab3d3d2496d | 9edf0457a1b1f146f217e39ef1c8e6ee6dae2505b148faa997c128e0bf4fdba3 | 00d26c287203 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The step and the task `ci:free-disk` go away, because no entry makes two builds."] | fixed | 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  |  | No requirement and no read check carries the removal of the step and the task ci:free-disk. Only D2 and tasks 1.1 and 1.2 hold it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"On a runner with no cache volume, only the entry of a system saves the Rust cache of GitHub."] | fixed | 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  |  | No requirement carries the rule that only the entry of a system saves the Rust cache of GitHub. D3 is in no row of the requirement map, and task 1.3 covers none. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The entry of the slow connect"],"the matrix of the job `rust` holds the key `slow` with the one value `false`"] | fixed | 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  |  | The planned matrix test does not test the type of `slow`. The `ci` fixture reads each value as text, so `slow: ["false"]` passes like `slow: [false]`. In GitHub the text is truthy, so no entry would run check or build. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scripts"],"Each other scenario of the two requirements keeps its test, and the change does not edit it."] | fixed | 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  |  | Task 2.1 says that each other scenario of the two requirements keeps its test. The scenario "Only an edit asks for the earlier result" has none: no test reads the `if` of the step `earlier`. The gap is older than this change. |
| R-5 | 1 | 1 | suggestion | deviates-design |  | ["artifact",["specs/developer-workflow/spec.md","Scenario: CI runs the build task"],"neither the step nor the job has `continue-on-error`"] | fixed | 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  | scope? in-change 0.62 | Task 1.1 leaves the `continue-on-error` step of "CI runs the build task" to review alone, which the rules of the project permit. The new test already reads the same job and steps, so it can hold this step too. |
| R-6 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"A commit whose run with a slow connect did not pass gets no skip of the Rust check for an edit, and no release."] | fixed | 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  | severity? should-fix 0.67 | I2 says that a commit whose slow-connect run did not pass gets no skip and no release. A commit with both systems passed and no slow-connect check at all gets both. A commit checked under the old workflow has this form, and `## Not covered` does not list it. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["explore.md","Assumptions"],"The checks of the commits f2164f91, 7d7e0a43 and e210c26b of `main`: `rust (${{ matrix.os }})`, skipped"] | fixed | 3f87e208ea61285133b8031e5e616ab3d3d2496d | 1 |  | severity? should-fix 0.75 | The test of I3 compares the script with the workflow, not with the name that GitHub shows. The exploration saw the raw name only for the old, simple expression. If GitHub shows the new one in another form, each skipped run ends later skips for that commit. No follow-up step reads the name. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/slow-connect-own-job/.openspec.yaml | 042d379aa92029f2a755a257577fc00219f29287 |  |
| openspec/changes/slow-connect-own-job/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/slow-connect-own-job/design.md | 64c408a7c9903666555ef3fa7de19c7ddbb57c15 |  |
| openspec/changes/slow-connect-own-job/explore.md | e6257b9c6e69a4535191083263978d63032a8e9e |  |
| openspec/changes/slow-connect-own-job/proposal.md | db97303eefe2235e13885fc371d32e42a3b1ace9 |  |
| openspec/changes/slow-connect-own-job/specs/developer-workflow/spec.md | 0f3ad9632cba3b60322e93d18e2865768689d4a2 |  |
| openspec/changes/slow-connect-own-job/tasks.md | sha256:9b7e33832580640b0e22460495fae019fee4b986caaa97affb25a59c09e34a4c |  |
