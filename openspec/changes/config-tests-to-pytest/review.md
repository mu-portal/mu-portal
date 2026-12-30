---
verdict: approve
phase: plan
reviewed_at: 2026-12-30T18:05:25+00:00
head: b713c83363db3ed795740016d7ec73e9ceaff981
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
| Change the scenarios | goal | One list of paths has no exceptions; A pull request runs the Rust check on macOS only where the platform can matter; Git hooks call the tasks; The main branch requires one check; The repository holds no signing identity; A task checks the change notes; The crate of the screen rules links no terminal crate; The released terminal client depends on two crates of the workspace; A change of a release file starts a dry run; CI runs the live tests for the changes that can break them; The client library links no network transport |
| move what stays to pytest | goal | One list of paths has no exceptions; The main branch requires one check; The repository holds no signing identity; A task checks the change notes; A change of a release file starts a dry run; CI runs the live tests for the changes that can break them |
| drop the rest | goal | Git hooks call the tasks; The main branch requires one check; The repository holds no signing identity; A task checks the change notes; The crate of the screen rules links no terminal crate; The released terminal client depends on two crates of the workspace; The client library links no network transport |
| then widen the skipped paths | goal | One list of paths has no exceptions; A pull request runs the Rust check on macOS only where the platform can matter |
| The 74 tests that move stand in `scripts/`. `repo_config.rs`, `release_tasks.rs`, `changelog.rs` and `client_task.rs` go away as a whole. The crate `serde-saphyr` goes away too, because only these tests use it. | what-changes | One list of paths has no exceptions; The main branch requires one check; The repository holds no signing identity; A task checks the change notes; A change of a release file starts a dry run; CI runs the live tests for the changes that can break them |
| `cargo-deny` refuses a fork in its list of sources that no crate uses. This setting in `deny.toml` takes the place of two tests. The checks `mise run lint:release` and `mise run lint:actions` already cover the other four. | what-changes | none |
| The skipped paths also hold `scripts/`, `packaging/`, `.github/rulesets/`, each workflow except `ci.yml`, `hk.pkl`, `renovate.json`, `dist-workspace.toml`, `.changie.yaml` and `pytest.toml`. A change of only skipped paths starts no Rust check, in CI and before a push. | what-changes | One list of paths has no exceptions |
| The specs lose seven scenarios, three scenarios become one, and five other scenarios or requirements get new words. The owner approved each one. | what-changes | One list of paths has no exceptions; A pull request runs the Rust check on macOS only where the platform can matter; Git hooks call the tasks; The main branch requires one check; The repository holds no signing identity; A task checks the change notes; The crate of the screen rules links no terminal crate; The released terminal client depends on two crates of the workspace; A change of a release file starts a dry run; CI runs the live tests for the changes that can break them; The client library links no network transport |
| seven requirements get a new name and keep their text, because OpenSpec refuses a delta that takes a scenario out of a requirement | what-changes | Git hooks call the tasks; The main branch requires one check; The repository holds no signing identity; A task checks the change notes; The crate of the screen rules links no terminal crate; The released terminal client depends on two crates of the workspace; The client library links no network transport |
| `mise.toml` installs PyYAML beside pytest, because the tests read workflows. `renovate.json` gets a rule that updates this pin. | what-changes | none |
| The Contributing pages about the build, the scripts, the review and the change notes say what is true after the change | what-changes | task 4.3 |
| so do the two review instructions of CodeRabbit about tests and the comments that name a dropped test | what-changes | none |
| A commit that changes a workflow, `hk.pkl` or `Cargo.lock` runs the new task `test:config`, which holds the tests of the configuration alone. | what-changes | none |
| `scripts/rust_systems.py` has no exception for `renovate.json` any more, because CI does not give it a skipped file. | what-changes | A pull request runs the Rust check on macOS only where the platform can matter |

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
| 1 | plan | pass | c8d16a44d03608d251448b4f4fa6263fce171103 | 6730e47645f1c0e70cb6639a6fa8c16375ec2209e95638794dae70d8ef640ea3 | 4cc6cefa292f | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | b713c83363db3ed795740016d7ec73e9ceaff981 | e41155c59df4581a9b41502335f9aeca21b627bdba7194cd06246618ab4203d4 | c6c63ad03549 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`cargo-deny` refuses a fork in its list of sources that no crate uses."] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | The new rule of the dependency policy, that an allowed fork which no crate uses fails, has no requirement. The spec has the requirement "Dependency policy", and the delta does not touch it. D7 and task 3.3 build the setting, and task 3.3 covers none. |
| R-2 | 1 | 1 | blocker | deviates-design | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A commit that changes a workflow, `hk.pkl` or `Cargo.lock` runs the new task `test:config`"] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | scope? in-change 0.85; severity? should-fix 0.60 | The new task test:config and its hook step have no requirement. The delta writes "Git hooks call the tasks" again with the list of the tasks that the hook before a commit calls, and the list holds neither test:config nor test:scripts. D5 and task 2.5 build the step, and task 2.5 covers none. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`mise.toml` installs PyYAML beside pytest, because the tests read workflows. `renovate.json` gets a rule that updates this pin."] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | The item about the PyYAML pin and its Renovate rule has no requirement and no read check. D4 and the tasks 1.1 and 1.2 build it, so only the item stands in the wrong place: a pin is a means of the tests and no behaviour. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"so do the two review instructions of CodeRabbit about tests and the comments that name a dropped test"] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | No read check covers the two CodeRabbit instructions. Task 4.3 orders the edit, but its read checks name four pages only. One instruction calls a workflow a file outside the skipped paths, which is false after the change for each workflow but ci.yml. |
| R-5 | 1 | 1 | should-fix | deviates-design | unmet-requirement | ["artifact",["design.md","D7: A tool takes the place of six tests"],"\| `each_action_of_a_release_has_a_commit`, `the_limits_of_the_token` \| `mise run lint:actions` \|"] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | scope? in-change 0.71 | `mise run lint:actions` does not enforce the limits of the app token that the dropped test `the_limits_of_the_token` holds. A run of its zizmor command on edited copies of release-tap.yml passed with status 0 for another repository plus `permission-workflows: write`, and for no `repositories` line. It failed only with no `permission-` input at all. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I5: A workflow of a release shows its secrets to the two steps that need them, and to no other."] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | I5 speaks of each workflow of a release, but the tests to move read a fixed list of five files. A new `release-<name>.yml` that names a signing secret passes `test_one_job_names_the_secrets` and `test_one_step_names_the_key_of_the_app`. The new pattern `release*.yml` also skips the Rust check for that file. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: The files that start a dry run"],"each path in that list names a file or a directory of the repository"] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | The new THEN step holds for each path of the list, but the Rust test to move leaves out the one path with a star in a file name, `.github/workflows/release*.yml`. Task 2.2 says that the moved test covers each path and does not name this case. A port as it is passes when that pattern matches no file. |
| R-8 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The shared parts are fixtures in `conftest.py`"],"`workflow` reads a workflow with the `BaseLoader` of PyYAML."] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  |  | D2 splits the release tests into files, and test_release_verify.py and test_release_sign.py both need the signing identifier. D3 shares only three fixtures, so the one Rust constant becomes several Python literals beside the one in test_homebrew_cask.py. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: One file for each task of a release, and two files for the configuration"],"`release:crates`, `release:licenses` and `release:sbom`"] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | severity? suggestion 0.65 | The two target names of a release are shared constants of one Rust file. D2 splits their users over several Python files, and the design names no shared place for them. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The approved table decides about each test"],"Three moved tests check less than before."] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | severity? should-fix 0.66 | pap-5: D1 says that three moved tests check less than before, but a fourth does too. The Rust test one_path_list_decides_the_skip compares skippedPaths with a fixed list, and the moved one compares only the three copies. So the goal "apart from the three that D1 names" is not true.; ped-4: A pattern that is wrong in all three lists at once passes the moved `test_one_path_list_decides_the_skip`, while the Rust test of today also compares the list with fixed patterns. So a fourth moved test checks less than before, and neither D1 nor `## Not covered` says so. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D9: The pages and the instructions follow the change"],"The pages about the build, the scripts, the review and the change notes state the longer list"] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | severity? should-fix 0.78 | D9 lists four Contributing pages, but the decision page client-layers.md names two tests that rows 144 and 151 drop: tui_to_client_fails and client_to_rustls_fails. Only the general sentence of task 4.3 about pages that name a dropped test can find it. |
| R-12 | 1 | 1 | note | in-change |  | ["path","scripts/test_release_tap.py",13] | fixed | a3892bc24a8637f3104a39c3c136fc06d0a51c6a | 1 |  | severity? suggestion 0.64 | The repository root expression already stands in several tests of scripts/, and the new test files need it too. D3 names no shared fixture for it, while the Rust tests had one helper. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/config-tests-to-pytest/.openspec.yaml | d8de5dd7b11a83dec6a24eeb83441363b94e44ca |  |
| openspec/changes/config-tests-to-pytest/clarify.md | d93173073d4b00b3aac64cb50710eaace43959ec |  |
| openspec/changes/config-tests-to-pytest/design.md | a1704b160ac7ef5c6ce29c9d088375c388c1235d |  |
| openspec/changes/config-tests-to-pytest/explore.md | 6fb487f0761b0aeae0daae2e9cce76357f2a5ab7 |  |
| openspec/changes/config-tests-to-pytest/proposal.md | 0f07060f11ec96b9f3ac0659737b5c0329a758dd |  |
| openspec/changes/config-tests-to-pytest/specs/client-connection/spec.md | 5f225dd69589c4381460efdaf709eb4e5226678e |  |
| openspec/changes/config-tests-to-pytest/specs/developer-workflow/spec.md | decb2a1e2ccf8840242d4826849257f308e521d2 |  |
| openspec/changes/config-tests-to-pytest/specs/live-games/spec.md | 68dcce2de6d8aba29cd60f5d7ff75d6e107bebcb |  |
| openspec/changes/config-tests-to-pytest/specs/release/spec.md | f27aa1bb64dd0295ebacc0ba2023980c6e52403c |  |
| openspec/changes/config-tests-to-pytest/table.md | d4e1f0f41dd3c9996920b8c3e4e5a9b8400c0c39 |  |
| openspec/changes/config-tests-to-pytest/tasks.md | sha256:a05d43b99ca2d4b21453746dbf8e6749de6218ce93594b399e979d968211f542 |  |
