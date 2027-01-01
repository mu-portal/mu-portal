---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2027-01-01T04:15:06+00:00
head: cd2a171af33b691282b18a94c80de288c48db269
round: 3
next_id: 8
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
| R-4 | verify | blocker | in-change | the requirement 'CI runs each check' is PARTIAL: The code holds the whole sentence: all seven tasks are steps of the job hooks, docs:check is a step of the job docs, and no job or step there has a condition. The only gap is proof. Neither scenario has a test that fails if a step goes away, and no proof task covers them. design.md D2 chose review alone, so the operator decides if the read in this review is enough. | review > requirement — "CI runs each check" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-5 | verify | blocker | in-change | the requirement 'Git hooks run only fast checks of a commit' is PARTIAL: The code holds the whole sentence: hk.pkl has exactly the four top-level steps, the staged gitleaks scan, the commit-msg check and no pre-push hook. The only gap is proof. No test fails if a step or a pre-push hook comes back. Run 2 runs the plan command, but its record holds only exit status 0 and not the steps of the plan. tasks.md chose review alone for the first scenario, so the operator decides if the read in this review is enough. | review > requirement — "Git hooks run only fast checks of a commit" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-6 | verify | blocker | in-change | the requirement 'One list of paths has no exceptions' is PARTIAL: The code holds the whole sentence: both copies hold the 17 patterns of the scenario in the same order, and no other. The test proves that the copies are equal. The only gap is the part of the THEN that names each pattern and 'no other pattern': if both copies lose docs/** or gain crates/**, the test passes. design.md D3 leaves that part to review, so the operator decides if the read in this review is enough. | review > requirement — "One list of paths has no exceptions" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-7 | verify | blocker | in-change | the requirement 'The release workflow matches its settings' is PARTIAL: The code holds for the whole requirement: no wrong result was found. Only the test question fails. No test or run fails if the step `mise run lint:release` leaves the job `hooks` (scenario 'CI runs the task'), or if the task loses `--check` or the settings gain `allow-dirty` (scenario 'A task compares the two'). The plan leaves both to review alone on purpose (design.md D2, task 1.3), and the page contributing/scripts forbids a test that only repeats a line of a file. So no code fix is due: the operator decides whether review alone is enough proof for these two scenarios. | review > requirement — "The release workflow matches its settings" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-4 | blocker | accepted | The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. | https://github.com/mu-portal/mu-portal/issues/1212 |
| R-5 | blocker | accepted | The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. | https://github.com/mu-portal/mu-portal/issues/1212 |
| R-6 | blocker | accepted | The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. | https://github.com/mu-portal/mu-portal/issues/1212 |
| R-7 | blocker | accepted | The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. | https://github.com/mu-portal/mu-portal/issues/1212 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8723112a441027eaaf81ea427f4a40478208ed62 | 623e37bf2f7a06855ce784aa18df336d6c66ac75e1ca996beffef55abdbe8112 | 2f4f95c5cb89 | changes-requested | 3 | 0 | 0 | 0 |  |
| 2 | plan | check | 265cebcce77d997432453cbb4fde9e66c0f23d24 | 8793cfd1d0debbc69e963e304081996149eebff65fb4026b7f9253d169c75d83 | 2f4f95c5cb89 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | cd2a171af33b691282b18a94c80de288c48db269 | 59a679d312b7445f2731527c1e8b2c2456af6625724763c5b2544a6230221bec | 2f4f95c5cb89 | changes-requested | 4 | 0 | 0 | 3 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI runs each check | PARTIAL | .github/workflows/ci.yml:4 — "pull_request:"; .github/workflows/ci.yml:9 — "branches: [main]"; .github/workflows/ci.yml:231 — "- run: mise run docs:check"; .github/workflows/ci.yml:245 — "- run: mise run lint:files"; .github/workflows/ci.yml:251 — "- run: mise run test:scripts"; mise.toml:251 — "run = "pytest scripts""; mise.toml:255 — "run = "pytest scripts/test_config.py scripts/test_release_config.py""; design.md > D2: CI stays as it is — "Enforced by review alone. A test of these steps can only repeat lines of the workflow." | The code holds the whole sentence: all seven tasks are steps of the job hooks, docs:check is a step of the job docs, and no job or step there has a condition. The only gap is proof. Neither scenario has a test that fails if a step goes away, and no proof task covers them. design.md D2 chose review alone, so the operator decides if the read in this review is enough. | 3 |
| Git hooks run only fast checks of a commit | PARTIAL | hk.pkl:9 — "check = "mise run fmt""; hk.pkl:11 — "["toml"] = Builtins.taplo"; hk.pkl:13 — "["yaml"] {"; hk.pkl:17 — "["merge-conflict"] = Builtins.check_merge_conflict"; hk.pkl:25 — "["secrets"] = (Builtins.gitleaks) { scan = "staged" }"; hk.pkl:31 — "["conventional"] = Builtins.check_conventional_commit"; tasks.md > 1. The hooks and the test — "Review alone covers the scenario "The hook file wires the tasks"." | The code holds the whole sentence: hk.pkl has exactly the four top-level steps, the staged gitleaks scan, the commit-msg check and no pre-push hook. The only gap is proof. No test fails if a step or a pre-push hook comes back. Run 2 runs the plan command, but its record holds only exit status 0 and not the steps of the plan. tasks.md chose review alone for the first scenario, so the operator decides if the read in this review is enough. | 3 |
| One list of paths has no exceptions | PARTIAL | .github/workflows/ci.yml:77 — "- '**'"; .github/workflows/ci.yml:94 — "- '!**/*.md'"; .github/workflows/ci.yml:167 — "/*"; .github/workflows/ci.yml:184 — "!**/*.md"; scripts/test_config.py:77 — "assert checkout["sparse-checkout"].splitlines() == ["/*", *excluded]"; design.md > D3: The test of the skipped paths compares the two copies in CI — "A review checks that the patterns are the ones of the spec, as it did for the list in `hk.pkl`." | The code holds the whole sentence: both copies hold the 17 patterns of the scenario in the same order, and no other. The test proves that the copies are equal. The only gap is the part of the THEN that names each pattern and 'no other pattern': if both copies lose docs/** or gain crates/**, the test passes. design.md D3 leaves that part to review, so the operator decides if the read in this review is enough. | 3 |
| The release workflow matches its settings | PARTIAL | mise.toml:230 — "run = "dist generate --check""; .github/workflows/ci.yml:248 — "- run: mise run lint:release"; mise.toml:12 — "cargo-dist = "0.34.0""; dist-workspace.toml:8 — "cargo-dist-version = "0.34.0""; tasks.md > 1. The hooks and the test — "Review alone covers the scenarios "The jobs hold the checks" and "CI runs the task"."; design.md > D2: CI stays as it is — "Enforced by review alone. A test of these steps can only repeat lines of the workflow." | The code holds for the whole requirement: no wrong result was found. Only the test question fails. No test or run fails if the step `mise run lint:release` leaves the job `hooks` (scenario 'CI runs the task'), or if the task loses `--check` or the settings gain `allow-dirty` (scenario 'A task compares the two'). The plan leaves both to review alone on purpose (design.md D2, task 1.3), and the page contributing/scripts forbids a test that only repeats a line of a file. So no code fix is due: the operator decides whether review alone is enough proof for these two scenarios. | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The jobs hold the checks |  | missing | not-run | 3 |
| CI runs the tests of the configuration |  | missing | not-run | 3 |
| The hook file wires the tasks |  | missing | not-run | 3 |
| The explicit hook keeps the top-level steps | [{"command":"hk run pre-commit --all --plan"}] | partial | pass | 3 |
| The copies of the list are equal | [{"file":"scripts/test_config.py","test":"test_one_path_list_decides_the_skip"}] | partial | pass | 3 |
| A task compares the two | [{"command":"mise run lint:release"}] | partial | pass | 3 |
| CI runs the task |  | missing | not-run | 3 |
| One release of dist | [{"command":"mise run lint:release"}] | covered | pass | 3 |

### Not run

- The jobs hold the checks: ci.yml at head meets each THEN by a read. No test or run asserts the steps of the jobs hooks and docs. design.md D2 leaves this to review alone.
- CI runs the tests of the configuration: mise.toml at head meets the THEN by a read. No test compares the tasks test:config and test:scripts.
- The hook file wires the tasks: hk.pkl at head meets each THEN by a read. The only test that reads hk.pkl checks its release pins. Task 1.2 leaves this to review alone.
- CI runs the task: The step is at ci.yml:248 with no condition, but no test or run fails if it goes away. Task 1.3 and design.md D2 leave it to review alone.

## Verification runs

- exit 0: `mise exec -- pytest scripts/test_config.py` (round 3)
- exit 0: `hk run pre-commit --all --plan` (round 3)
- exit 0: `mise run lint:actions` (round 3)
- exit 0: `mise run lint:release` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run test:scripts` (round 3)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_one_path_list_decides_the_skip` (round 3)

## Dropped

None.

## Lens notes

- verify: The three PARTIAL grades come only from missing automated proof. The code of each requirement holds at head, and design.md or tasks.md states that review alone covers the unproved parts.
- verify: All read checks of tasks 2.1 to 2.4 hold at head.
- verify: Invariant I2 holds: test_one_path_list_decides_the_skip exists and fails if one of the two copies changes. Invariant I1 names no test, and ci.yml meets it by a read.
- verify: build.md and the decision page say that CI runs every check. CI runs no secret scan, which Not covered of design.md states.
- verify: CONTRIBUTING.md still names `mise run check` as the first step after the install. It does not tie it to a push, so it does not go against the goal.
- verify: The PARTIAL grade rests only on the missing test of scenarios that the plan gives to review alone. A read at head confirms the THEN of each of the three scenarios.
- verify: No *.toml file of the repository holds `allow-dirty`, and the job `hooks` has no `if` and no `continue-on-error`.
- verify: R-1 and R-2 of prior.json are gone: task 1.3 now names a proof for 'A task compares the two' and for 'One release of dist'. R-3 belongs to a requirement of another batch.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Scenario: A task compares the two"],"the release settings hold no `allow-dirty`, which turns that check off"] | resolved | resolved in round 3 from fixed 265cebcce77d997432453cbb4fde9e66c0f23d24 | 1 |  |  | No task names a proof for the release scenario 'A task compares the two'. Task 1.3 covers its requirement, but names only 'CI runs the task' and verifies with lint:actions. The files meet the scenario today, so only the plan lacks the proof. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Scenario: One release of dist"],"a reader compares the release of `dist` in `mise.toml` with the one in the release settings"] | resolved | resolved in round 3 from fixed 265cebcce77d997432453cbb4fde9e66c0f23d24 | 1 |  | severity? should-fix 0.70 | No task names a proof for the release scenario 'One release of dist'. Task 1.3 covers its requirement, but its verification, lint:actions, never reads the two pins. Both pins are 0.34.0 today, so only the plan lacks the proof. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The hooks and the test"],"It is the test of the scenario \\"The copies of the list are equal\\"."] | resolved | resolved in round 3 from fixed 265cebcce77d997432453cbb4fde9e66c0f23d24 | 1 |  |  | Task 1.1 calls the test the proof of 'The copies of the list are equal', but the test proves only equality. If both copies lose a path or gain one such as crates/**, it passes, and the THEN step names each pattern and 'no other'. D3 leaves that to a review that no task names. |
| R-4 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"CI runs each check"] | accepted | ticket: https://github.com/mu-portal/mu-portal/issues/1212; reason: The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. |  | operator override |  | the requirement 'CI runs each check' is PARTIAL: The code holds the whole sentence: all seven tasks are steps of the job hooks, docs:check is a step of the job docs, and no job or step there has a condition. The only gap is proof. Neither scenario has a test that fails if a step goes away, and no proof task covers them. design.md D2 chose review alone, so the operator decides if the read in this review is enough. |
| R-5 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Git hooks run only fast checks of a commit"] | accepted | ticket: https://github.com/mu-portal/mu-portal/issues/1212; reason: The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. |  | operator override |  | the requirement 'Git hooks run only fast checks of a commit' is PARTIAL: The code holds the whole sentence: hk.pkl has exactly the four top-level steps, the staged gitleaks scan, the commit-msg check and no pre-push hook. The only gap is proof. No test fails if a step or a pre-push hook comes back. Run 2 runs the plan command, but its record holds only exit status 0 and not the steps of the plan. tasks.md chose review alone for the first scenario, so the operator decides if the read in this review is enough. |
| R-6 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One list of paths has no exceptions"] | accepted | ticket: https://github.com/mu-portal/mu-portal/issues/1212; reason: The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. |  | operator override |  | the requirement 'One list of paths has no exceptions' is PARTIAL: The code holds the whole sentence: both copies hold the 17 patterns of the scenario in the same order, and no other. The test proves that the copies are equal. The only gap is the part of the THEN that names each pattern and 'no other pattern': if both copies lose docs/** or gain crates/**, the test passes. design.md D3 leaves that part to review, so the operator decides if the read in this review is enough. |
| R-7 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The release workflow matches its settings"] | accepted | ticket: https://github.com/mu-portal/mu-portal/issues/1212; reason: The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. |  | operator override |  | the requirement 'The release workflow matches its settings' is PARTIAL: The code holds for the whole requirement: no wrong result was found. Only the test question fails. No test or run fails if the step `mise run lint:release` leaves the job `hooks` (scenario 'CI runs the task'), or if the task loses `--check` or the settings gain `allow-dirty` (scenario 'A task compares the two'). The plan leaves both to review alone on purpose (design.md D2, task 1.3), and the page contributing/scripts forbids a test that only repeats a line of a file. So no code fix is due: the operator decides whether review alone is enough proof for these two scenarios. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .coderabbit/instructions/no-rust-for-text.md | 469ee9276930b19300ccd99eaf5cb78f97c53126 | sha256:b1ae98869fcab09c45da823409c725026d361e9478405a96038ce20eca7c8ce2 |
| .coderabbit/instructions/no-test-of-text.md | 63dce5a030ed26f19a972d4ca937fcc06c05530f | sha256:c3dac3acafe5f10138d0b0d8cafadbc6984b7ae76125e4d322c6f41174d7738a |
| .github/pull_request_template.md | 68e9f54400a729a151dbff7b65b8c8f885b02130 | sha256:115696daaf7e13226c61e5fa65da28faf4eb20eb7f513aa69b70b9c1c6df7b00 |
| .github/workflows/ci.yml | 938a0dc74d78cd2278b7dff671fb2bc6179876b6 | sha256:537ba85fb0073ccc027803ff115c796f18a9e9cb15dc121b25cd0539b75c2597 |
| docs/src/content/docs/contributing/build.md | cf59dcf116b958b79a0331e14436ccd255ae6dbe | sha256:125c83d26ed8d8017bba54c653e9dc22c7f4fcd6ce2049dbbc1cf0acec6e5bf0 |
| docs/src/content/docs/contributing/changelog.md | 73b3926060a4e9d860c251457ebef3587ff8a391 | sha256:93f4f8a906723ba4a7176eecd30677f6016d5b12b67400ecb58ed0ff4d9cddcd |
| docs/src/content/docs/contributing/review.md | 6e23f1a87827c51484c9c27a0c4a64b905663d90 | sha256:753ad4b83fb5f1d8a0b42d260901265538df39312629268e653c67a5c62e06f1 |
| docs/src/content/docs/contributing/scripts.md | 129f86d71f3931f5a1e0016d3cb641acc7d6a824 | sha256:347c9935c9ff51e4cad4ea053652fbd9cea0275ccfc7e3283f0a2abecf66724f |
| docs/src/content/docs/decisions/developer-workflow.md | ecfe94f157395376be5fa46de18e8118981954a6 | sha256:5377ae3f26aac2fc3d6feef21261922733cbd531b2bbbd7e994b6e9ab2a0a595 |
| hk.pkl | 6ef1806d4648c5f630d887b8dcf7ecd392173d27 | sha256:a940bb5799089e2535dadf0dd2d774d2859b9590af1461f78b69e2bd8359b896 |
| openspec/changes/hooks-light/.openspec.yaml | 9057526d6e1b369e632c295a9e91c7ec1011f45a |  |
| openspec/changes/hooks-light/clarify.md | bb571558fe0845e2317f4cb15ca801b5cec67209 |  |
| openspec/changes/hooks-light/design.md | a2cfcad07e1de028895f2ae426bd0aa6d56bf8e6 |  |
| openspec/changes/hooks-light/explore.md | 991b55972b46637b88805df1e25d40b3b0af6347 |  |
| openspec/changes/hooks-light/proposal.md | e78cfc60ca7b940e957fe50ae6633591d717d3b1 |  |
| openspec/changes/hooks-light/specs/developer-workflow/spec.md | 3adf424962395f5693ffef0d7cd39c5f84fe081d |  |
| openspec/changes/hooks-light/specs/release/spec.md | c412499dc34345cf4525fde409894a47e4c9019f |  |
| openspec/changes/hooks-light/tasks.md | sha256:5d3063751a226b4f47f69d6c2f75ed777da1ff4284b5a7ee5eb867aba43a7c3b |  |
| openspec/config.yaml | 40ea275de8867adb0ce76bb854fe9c85f0e787d1 | sha256:8deed2c41ebe6334b76bc73d7fbbd01931c030f4d45eb8d0dca30387452aa7da |
| openspec/review.json | absent |  |
| scripts/test_config.py | 3a154c249de29d5508fbd414d5d65c2de0f2eab3 | sha256:cd6eb958486afafc1a5648514f952d0157e3046aa134dbfdcb6b009e5e37263e |

## Plan review (2027-01-01)

Verdict approve at head 265cebcce77d997432453cbb4fde9e66c0f23d24.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
