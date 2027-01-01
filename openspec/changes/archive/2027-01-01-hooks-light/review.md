---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2027-01-01T04:24:39+00:00
head: 0993ea7bacc5f5b9a893566296110a78b31b9a8b
round: 4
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

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-4 | verify | blocker | the requirement 'CI runs each check' is PARTIAL: The code holds the whole sentence: the seven tasks are steps of the job hooks, docs:check is a step of the job docs, and no job or step there has a condition. The only gap is proof: neither scenario has a test that fails without its behavior, and no proof task covers them. design.md D2 chose review alone. Row R-4 of prior.json accepted this same gap, and nothing at head changes it. | review > requirement — "CI runs each check" |
| R-5 | verify | blocker | the requirement 'Git hooks run only fast checks of a commit' is PARTIAL: The code holds the whole sentence: hk.pkl has exactly the four top-level steps, the staged gitleaks scan, the commit message check and no pre-push hook. The only gap is proof: no test fails if a removed step or a pre-push hook comes back, and run 2 records only the exit status of the plan. Task 1.2 chose review alone for the first scenario. Row R-5 of prior.json accepted this same gap, and nothing at head changes it. | review > requirement — "Git hooks run only fast checks of a commit" |
| R-6 | verify | blocker | the requirement 'One list of paths has no exceptions' is PARTIAL: The code holds the whole sentence: both copies hold the 17 patterns of the scenario in the same order, and no other. The test proves that the copies are equal. The only gap is the THEN that names each pattern and 'no other pattern': if both copies lose docs/** or gain crates/**, the test passes. design.md D3 leaves that part to review. Row R-6 of prior.json accepted this same gap, and nothing at head changes it. | review > requirement — "One list of paths has no exceptions" |
| R-7 | verify | blocker | the requirement 'The release workflow matches its settings' is PARTIAL: The code holds for the whole requirement: no wrong result was found. Only the proof is short. No test or run fails if the step `mise run lint:release` leaves the job `hooks` or gets a condition (scenario 'CI runs the task'), or if the task loses `--check` or the settings gain `allow-dirty` (scenario 'A task compares the two'). design.md D2 and task 1.3 leave both to review alone on purpose, and contributing/scripts forbids a test that only repeats a line of a file. No code fix is due. This is the same gap as the accepted row R-7. | review > requirement — "The release workflow matches its settings" |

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
| 4 | implementation | retry | 0993ea7bacc5f5b9a893566296110a78b31b9a8b | 59a679d312b7445f2731527c1e8b2c2456af6625724763c5b2544a6230221bec | 2f4f95c5cb89 | approve-with-notes | 0 | 4 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI runs each check | PARTIAL | .github/workflows/ci.yml:9 — "branches: [main]"; .github/workflows/ci.yml:231 — "- run: mise run docs:check"; .github/workflows/ci.yml:245 — "- run: mise run lint:files"; .github/workflows/ci.yml:251 — "- run: mise run test:scripts"; mise.toml:251 — "run = "pytest scripts""; mise.toml:255 — "run = "pytest scripts/test_config.py scripts/test_release_config.py"" | The code holds the whole sentence: the seven tasks are steps of the job hooks, docs:check is a step of the job docs, and no job or step there has a condition. The only gap is proof: neither scenario has a test that fails without its behavior, and no proof task covers them. design.md D2 chose review alone. Row R-4 of prior.json accepted this same gap, and nothing at head changes it. | 4 |
| Git hooks run only fast checks of a commit | PARTIAL | hk.pkl:9 — "check = "mise run fmt""; hk.pkl:17 — "["merge-conflict"] = Builtins.check_merge_conflict"; hk.pkl:25 — "["secrets"] = (Builtins.gitleaks) { scan = "staged" }"; hk.pkl:31 — "["conventional"] = Builtins.check_conventional_commit" | The code holds the whole sentence: hk.pkl has exactly the four top-level steps, the staged gitleaks scan, the commit message check and no pre-push hook. The only gap is proof: no test fails if a removed step or a pre-push hook comes back, and run 2 records only the exit status of the plan. Task 1.2 chose review alone for the first scenario. Row R-5 of prior.json accepted this same gap, and nothing at head changes it. | 4 |
| One list of paths has no exceptions | PARTIAL | .github/workflows/ci.yml:77 — "- '**'"; .github/workflows/ci.yml:94 — "- '!**/*.md'"; .github/workflows/ci.yml:167 — "/*"; .github/workflows/ci.yml:184 — "!**/*.md"; scripts/test_config.py:77 — "assert checkout["sparse-checkout"].splitlines() == ["/*", *excluded]" | The code holds the whole sentence: both copies hold the 17 patterns of the scenario in the same order, and no other. The test proves that the copies are equal. The only gap is the THEN that names each pattern and 'no other pattern': if both copies lose docs/** or gain crates/**, the test passes. design.md D3 leaves that part to review. Row R-6 of prior.json accepted this same gap, and nothing at head changes it. | 4 |
| The release workflow matches its settings | PARTIAL | mise.toml:230 — "run = "dist generate --check""; mise.toml:12 — "cargo-dist = "0.34.0""; dist-workspace.toml:8 — "cargo-dist-version = "0.34.0""; .github/workflows/ci.yml:248 — "- run: mise run lint:release"; openspec/changes/archive/2026-12-30-config-tests-to-pytest/design.md:15 — "A run with another number showed it." | The code holds for the whole requirement: no wrong result was found. Only the proof is short. No test or run fails if the step `mise run lint:release` leaves the job `hooks` or gets a condition (scenario 'CI runs the task'), or if the task loses `--check` or the settings gain `allow-dirty` (scenario 'A task compares the two'). design.md D2 and task 1.3 leave both to review alone on purpose, and contributing/scripts forbids a test that only repeats a line of a file. No code fix is due. This is the same gap as the accepted row R-7. | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The jobs hold the checks |  | missing | not-run | 4 |
| CI runs the tests of the configuration |  | missing | not-run | 4 |
| The hook file wires the tasks |  | missing | not-run | 4 |
| The explicit hook keeps the top-level steps | [{"command":"hk run pre-commit --all --plan"}] | partial | pass | 4 |
| The copies of the list are equal | [{"file":"scripts/test_config.py","test":"test_one_path_list_decides_the_skip"}] | partial | pass | 4 |
| A task compares the two | [{"command":"mise run lint:release"}] | partial | pass | 4 |
| CI runs the task |  | missing | not-run | 4 |
| One release of dist | [{"command":"mise run lint:release"}] | covered | pass | 4 |

### Not run

- The jobs hold the checks: A read of ci.yml confirms each THEN. No test fails if a step leaves the job hooks or docs, or gets a condition. design.md D2 leaves it to review alone.
- CI runs the tests of the configuration: A read of mise.toml confirms the THEN: both files of test:config are in scripts/, which test:scripts gives to pytest. No test compares the two tasks.
- The hook file wires the tasks: A read of hk.pkl confirms each THEN. No test reads the steps or the hooks of the file. Task 1.2 leaves it to review alone.
- CI runs the task: By a read, the job `hooks` has the step with no condition. No test fails if the step goes away or gets a condition. Task 1.3 leaves this scenario to review alone.

## Verification runs

- exit 0: `mise exec -- pytest scripts/test_config.py` (round 4)
- exit 0: `hk run pre-commit --all --plan` (round 4)
- exit 0: `mise run lint:actions` (round 4)
- exit 0: `mise run lint:release` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `mise run test:scripts` (round 4)
- exit 0: `mise exec -- pytest scripts/test_config.py::test_one_path_list_decides_the_skip` (round 4)

## Dropped

None.

## Lens notes

- verify: No defect was found in the code of the three requirements. Each PARTIAL grade rests only on missing test proof, which the plan leaves to review and which rows R-4, R-5 and R-6 already accepted.
- verify: All nine tasks are done, and each read check of tasks.md holds at head.
- verify: The decision page says that CI runs the checks and names the secret scan as the one exception. This agrees with the Not covered part of design.md, so the read check of task 2.3 holds.
- verify: The grade of 'The release workflow matches its settings' repeats the accepted row R-7. The code is unchanged in this respect, and there is no new evidence and no new defect.
- verify: That `dist generate --check` refuses a different release of dist rests on the recorded probe in openspec/changes/archive/2026-12-30-config-tests-to-pytest/design.md line 15. This review did not read the source of dist.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Scenario: A task compares the two"],"the release settings hold no `allow-dirty`, which turns that check off"] | resolved | resolved in round 3 from fixed 265cebcce77d997432453cbb4fde9e66c0f23d24 | 1 |  |  | No task names a proof for the release scenario 'A task compares the two'. Task 1.3 covers its requirement, but names only 'CI runs the task' and verifies with lint:actions. The files meet the scenario today, so only the plan lacks the proof. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Scenario: One release of dist"],"a reader compares the release of `dist` in `mise.toml` with the one in the release settings"] | resolved | resolved in round 3 from fixed 265cebcce77d997432453cbb4fde9e66c0f23d24 | 1 |  | severity? should-fix 0.70 | No task names a proof for the release scenario 'One release of dist'. Task 1.3 covers its requirement, but its verification, lint:actions, never reads the two pins. Both pins are 0.34.0 today, so only the plan lacks the proof. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The hooks and the test"],"It is the test of the scenario \\"The copies of the list are equal\\"."] | resolved | resolved in round 3 from fixed 265cebcce77d997432453cbb4fde9e66c0f23d24 | 1 |  |  | Task 1.1 calls the test the proof of 'The copies of the list are equal', but the test proves only equality. If both copies lose a path or gain one such as crates/**, it passes, and the THEN step names each pattern and 'no other'. D3 leaves that to a review that no task names. |
| R-4 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"CI runs each check"] | accepted | ticket: https://github.com/mu-portal/mu-portal/issues/1212; reason: The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. |  | operator override |  | the requirement 'CI runs each check' is PARTIAL: The code holds the whole sentence: all seven tasks are steps of the job hooks, docs:check is a step of the job docs, and no job or step there has a condition. The only gap is proof. Neither scenario has a test that fails if a step goes away, and no proof task covers them. design.md D2 chose review alone, so the operator decides if the read in this review is enough. |
| R-5 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Git hooks run only fast checks of a commit"] | accepted | ticket: https://github.com/mu-portal/mu-portal/issues/1212; reason: The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. |  | operator override |  | the requirement 'Git hooks run only fast checks of a commit' is PARTIAL: The code holds the whole sentence: hk.pkl has exactly the four top-level steps, the staged gitleaks scan, the commit-msg check and no pre-push hook. The only gap is proof. No test fails if a step or a pre-push hook comes back. Run 2 runs the plan command, but its record holds only exit status 0 and not the steps of the plan. tasks.md chose review alone for the first scenario, so the operator decides if the read in this review is enough. |
| R-6 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One list of paths has no exceptions"] | accepted | ticket: https://github.com/mu-portal/mu-portal/issues/1212; reason: The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. |  | operator override |  | the requirement 'One list of paths has no exceptions' is PARTIAL: The code holds the whole sentence: both copies hold the 17 patterns of the scenario in the same order, and no other. The test proves that the copies are equal. The only gap is the part of the THEN that names each pattern and 'no other pattern': if both copies lose docs/** or gain crates/**, the test passes. design.md D3 leaves that part to review, so the operator decides if the read in this review is enough. |
| R-7 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The release workflow matches its settings"] | accepted | ticket: https://github.com/mu-portal/mu-portal/issues/1212; reason: The owner accepts these on review alone. The code meets each requirement at head, design D2 and D3 leave these points to review, and a new test would mostly repeat lines of the workflow and hook files. |  | operator override |  | the requirement 'The release workflow matches its settings' is PARTIAL: The code holds for the whole requirement: no wrong result was found. Only the test question fails. No test or run fails if the step `mise run lint:release` leaves the job `hooks` (scenario 'CI runs the task'), or if the task loses `--check` or the settings gain `allow-dirty` (scenario 'A task compares the two'). The plan leaves both to review alone on purpose (design.md D2, task 1.3), and the page contributing/scripts forbids a test that only repeats a line of a file. So no code fix is due: the operator decides whether review alone is enough proof for these two scenarios. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .coderabbit/instructions/no-rust-for-text.md | 469ee9276930b19300ccd99eaf5cb78f97c53126 | sha256:b1ae98869fcab09c45da823409c725026d361e9478405a96038ce20eca7c8ce2 |
| .coderabbit/instructions/no-test-of-text.md | 63dce5a030ed26f19a972d4ca937fcc06c05530f | sha256:c3dac3acafe5f10138d0b0d8cafadbc6984b7ae76125e4d322c6f41174d7738a |
| .github/pull_request_template.md | 68e9f54400a729a151dbff7b65b8c8f885b02130 | sha256:115696daaf7e13226c61e5fa65da28faf4eb20eb7f513aa69b70b9c1c6df7b00 |
| .github/workflows/ci.yml | 9edb6cd9aa62a3d279197638bda2984a3e1d9400 | sha256:285000f30d088c215626c43e3c745d8c5db2d17d65e42c0eb7e34ed0fed46acf |
| docs/src/content/docs/contributing/build.md | 94b376f913201289f6c9a2122ff63ff1143fb99e | sha256:9c1b4dafe6d94aca4eb1c716109119a8801e751a8885271debf257b9b78144c8 |
| docs/src/content/docs/contributing/changelog.md | d03f50115f227435f28bccaa35a907b42feca01b | sha256:bda8904a571b9aa4d725788d54a3692f81c9ca112d771d7530db297b9d6c4f02 |
| docs/src/content/docs/contributing/review.md | 6e23f1a87827c51484c9c27a0c4a64b905663d90 | sha256:753ad4b83fb5f1d8a0b42d260901265538df39312629268e653c67a5c62e06f1 |
| docs/src/content/docs/contributing/scripts.md | 129f86d71f3931f5a1e0016d3cb641acc7d6a824 | sha256:347c9935c9ff51e4cad4ea053652fbd9cea0275ccfc7e3283f0a2abecf66724f |
| docs/src/content/docs/decisions/developer-workflow.md | 9b41a4db0b6c731042f6f2f8fc23574bca80836b | sha256:8ab400d8aad2f81c151730e0d1afe60c386c14d575997316c9200771cd98d3fc |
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
