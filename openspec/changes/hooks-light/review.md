---
verdict: changes-requested
phase: plan
reviewed_at: 2027-01-01T03:55:45+00:00
head: 8723112a441027eaaf81ea427f4a40478208ed62
round: 1
next_id: 4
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
| The pre-push hook of hk goes away completely: the step check and the step docs. | goal | Git hooks run only fast checks of a commit |
| The pre-commit hook keeps only the fast checks of the staged files: the gitleaks scan, cargo fmt --check, the TOML check, the YAML syntax check and the check for merge conflict markers. | goal | Git hooks run only fast checks of a commit |
| The commit-msg hook with the Conventional Commits check stays. | goal | Git hooks run only fast checks of a commit |
| These steps leave the pre-commit hook: actions, release, changes, specs, audit, scripts, config. | goal | Git hooks run only fast checks of a commit |
| CI stays the place where every check runs. No check gets weaker in CI. | goal | CI runs each check; The release workflow matches its settings; One list of paths has no exceptions |
| The pages no longer tell a contributor to run mise run check before a push. They tell the contributor to run the tests of what changed. mise run check stays as a task for the whole check. | goal | task 2.1; task 2.2; task 2.4 |
| BREAKING for contributors: the hook before a push goes away, with its steps check and docs. | what-changes | Git hooks run only fast checks of a commit |
| The hook before a commit keeps the secret scan, cargo fmt --check, the TOML check, the YAML syntax check and the check for merge conflict markers. The steps actions, release, changes, specs, audit, scripts and config leave it. | what-changes | Git hooks run only fast checks of a commit |
| The hook of the commit message stays. | what-changes | Git hooks run only fast checks of a commit |
| CI keeps every check. Its jobs do not change. Two comments in .github/workflows/ci.yml that become false are corrected. | what-changes | CI runs each check; The release workflow matches its settings |
| The list of the skipped paths loses its copy in hk.pkl. The test of the copies compares the two copies in ci.yml. | what-changes | One list of paths has no exceptions |
| The pages, the pull request template, the OpenSpec context file and the CodeRabbit instructions no longer name the removed hook or steps. They ask a contributor to run the tests of what changed. | what-changes | task 2.1; task 2.2; task 2.3; task 2.4 |
| The page on versions asks the owner to run mise run check on the branch of a test version before the tag. CI does not run on a push of that branch. | what-changes | task 2.2 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | blocker | in-change | No task names a proof for the release scenario 'A task compares the two'. Task 1.3 covers its requirement, but names only 'CI runs the task' and verifies with lint:actions. The files meet the scenario today, so only the plan lacks the proof. | specs/release/spec.md > Scenario: A task compares the two — "the release settings hold no `allow-dirty`, which turns that check off" | In task 1.3, name the scenario 'A task compares the two': say that review alone covers it, by a read of lint:release in mise.toml and of dist-workspace.toml for allow-dirty. Add no test. |  |  | unmet-requirement |
| R-2 | plan-edges | blocker | in-change | No task names a proof for the release scenario 'One release of dist'. Task 1.3 covers its requirement, but its verification, lint:actions, never reads the two pins. Both pins are 0.34.0 today, so only the plan lacks the proof. | specs/release/spec.md > Scenario: One release of dist — "a reader compares the release of `dist` in `mise.toml` with the one in the release settings" | In task 1.3, name the scenario 'One release of dist' and add `mise run lint:release` to the verification, because that task compares the two pins. |  | severity? should-fix 0.70 | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | Task 1.1 calls the test the proof of 'The copies of the list are equal', but the test proves only equality. If both copies lose a path or gain one such as crates/**, it passes, and the THEN step names each pattern and 'no other'. D3 leaves that to a review that no task names. | tasks.md > 1. The hooks and the test — "It is the test of the scenario "The copies of the list are equal"." | In task 1.1, say that the test proves the equality and that review alone covers the exact patterns. In task 1.3, which already covers this requirement, add: make sure that the filter rust holds each pattern of the scenario and no other. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8723112a441027eaaf81ea427f4a40478208ed62 | 623e37bf2f7a06855ce784aa18df336d6c66ac75e1ca996beffef55abdbe8112 | 2f4f95c5cb89 | changes-requested | 3 | 0 | 0 | 0 |  |

## Judge

judge: 6 questions, 0.000 USD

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

- plan-approach: CONTRIBUTING.md lists mise run check as a first step after mise install. It does not say before a push, so the goal does not reach it, and no task changes it.
- plan-approach: The exit status 0 of hk run pre-push with no such hook is a probe that the exploration records. This review did not run it again. The installed hook entries are in the git configuration of the clone, as the design says.
- plan-edges: I1: Each check that no hook runs has a step in a CI job for each pull request and each push to main, except the Rust job for only skipped paths \| enforced at .github/workflows/ci.yml \| boundary test none, review alone by D2. Read: each row of the D2 table has its step, and the jobs hooks and docs have no condition. The Rust job is also skipped for an edit of a commit that already passed it, which the sentence of I1 leaves out.
- plan-edges: I2: The filter rust and the sparse checkout hold the same skipped paths \| enforced at scripts/test_config.py \| boundary test test_one_path_list_decides_the_skip, with the edges empty list, no `!` and one lost path. See ped-3 for a fault in both copies.
- plan-edges: I3: The hook before a commit runs only fmt, toml, yaml, merge-conflict and secrets \| enforced at hk.pkl \| boundary test none, the plan command of task 1.2 and review. Probe: a trimmed hk.pkl in the handoff directory gave a plan with exactly these five steps.
- plan-edges: I4: An installed pre-push entry does nothing when hk.pkl has no pre-push hook \| enforced at hk, which the project does not own \| boundary test none, listed in Not covered. Probe: `hk run pre-push --from-hook` with the trimmed file and one ref line exits 0.
- plan-edges: I5: The list of skipped paths has no exceptions \| enforced at scripts/test_config.py, because D3 asks that each pattern after the first starts with `!` \| boundary test test_one_path_list_decides_the_skip
- plan-edges: I6: Each test file of test:config is in the folder of test:scripts \| enforced at mise.toml \| boundary test none, a read in task 1.3. Read: both files are in scripts/.
- plan-edges: I7: The release workflow is the output of dist for the release settings \| enforced at mise run lint:release in the job hooks \| boundary test none needed, the tool is not the project's. See ped-1 and ped-2 for the scenarios that no task names.
- plan-edges: D3 lists what the changed test checks and leaves out the existing assertion that sparse-checkout-cone-mode is false (scripts/test_config.py:82). Keep it: the requirement 'The Rust job has no skipped file' asks for it, and without it equal texts do not give equal paths.
- plan-edges: The removal of the pre-push hook has a scenario line, 'the file holds no `pre-push` hook', and each removed requirement has a migration, so no breaking-unproven finding.
- plan-fit: `## Reuse` of design.md says the change adds no component. The plan edits hk.pkl, scripts/test_config.py, comments of ci.yml and text files. No row of the library-preference table applies.
- plan-fit: D3 keeps the existing test and its `workflow` and `repo` fixtures, and only moves the source of the list from hk.pkl to the filter `rust`. It adds no new helper or copy of the list.
- plan-fit: The D5 table in build.md is not yet written. The page scripts.md already has a table of test commands under `Run the tests`, so the author can link to it rather than repeat what each command runs.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Scenario: A task compares the two"],"the release settings hold no `allow-dirty`, which turns that check off"] |  |  |  |  |  | No task names a proof for the release scenario 'A task compares the two'. Task 1.3 covers its requirement, but names only 'CI runs the task' and verifies with lint:actions. The files meet the scenario today, so only the plan lacks the proof. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Scenario: One release of dist"],"a reader compares the release of `dist` in `mise.toml` with the one in the release settings"] |  |  |  |  | severity? should-fix 0.70 | No task names a proof for the release scenario 'One release of dist'. Task 1.3 covers its requirement, but its verification, lint:actions, never reads the two pins. Both pins are 0.34.0 today, so only the plan lacks the proof. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The hooks and the test"],"It is the test of the scenario \\"The copies of the list are equal\\"."] |  |  |  |  |  | Task 1.1 calls the test the proof of 'The copies of the list are equal', but the test proves only equality. If both copies lose a path or gain one such as crates/**, it passes, and the THEN step names each pattern and 'no other'. D3 leaves that to a review that no task names. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/hooks-light/.openspec.yaml | 9057526d6e1b369e632c295a9e91c7ec1011f45a |  |
| openspec/changes/hooks-light/clarify.md | bb571558fe0845e2317f4cb15ca801b5cec67209 |  |
| openspec/changes/hooks-light/design.md | af30d37d7291c3958fa792bee485661048e60a3b |  |
| openspec/changes/hooks-light/explore.md | 991b55972b46637b88805df1e25d40b3b0af6347 |  |
| openspec/changes/hooks-light/proposal.md | e78cfc60ca7b940e957fe50ae6633591d717d3b1 |  |
| openspec/changes/hooks-light/specs/developer-workflow/spec.md | 3adf424962395f5693ffef0d7cd39c5f84fe081d |  |
| openspec/changes/hooks-light/specs/release/spec.md | c412499dc34345cf4525fde409894a47e4c9019f |  |
| openspec/changes/hooks-light/tasks.md | sha256:c2947211a667c45e8085f27a31bfd4cc6ea0b61385d038dc291bfe21449d34ec |  |
