---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-30T17:50:22+00:00
head: c8d16a44d03608d251448b4f4fa6263fce171103
round: 1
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
| R-1 | plan-approach | blocker | in-change | The new rule of the dependency policy, that an allowed fork which no crate uses fails, has no requirement. The spec has the requirement "Dependency policy", and the delta does not touch it. D7 and task 3.3 build the setting, and task 3.3 covers none. | proposal.md > What Changes — "`cargo-deny` refuses a fork in its list of sources that no crate uses." | Add "Dependency policy" as a MODIFIED requirement of developer-workflow, with an allowed source that no crate uses in its list of denied things. Add its row to the requirement map, and name it in the Covers of task 3.3. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | deviates-design | The new task test:config and its hook step have no requirement. The delta writes "Git hooks call the tasks" again with the list of the tasks that the hook before a commit calls, and the list holds neither test:config nor test:scripts. D5 and task 2.5 build the step, and task 2.5 covers none. | proposal.md > What Changes — "A commit that changes a workflow, `hk.pkl` or `Cargo.lock` runs the new task `test:config`"; scope basis: proposal.md > What Changes — "seven requirements get a new name and keep their text" | Name test:scripts and test:config in "Git hooks call the tasks", with their paths in one scenario. Map the requirement to D5, and name it in the Covers of task 2.5. The owner approves the new words. |  | scope? in-change 0.85; severity? should-fix 0.60 | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | The item about the PyYAML pin and its Renovate rule has no requirement and no read check. D4 and the tasks 1.1 and 1.2 build it, so only the item stands in the wrong place: a pin is a means of the tests and no behaviour. | proposal.md > What Changes — "`mise.toml` installs PyYAML beside pytest, because the tests read workflows. `renovate.json` gets a rule that updates th" | Move the item from "What Changes" to "Impact" of proposal.md. D4 already holds the decision. |  |  | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | No read check covers the two CodeRabbit instructions. Task 4.3 orders the edit, but its read checks name four pages only. One instruction calls a workflow a file outside the skipped paths, which is false after the change for each workflow but ci.yml. | proposal.md > What Changes — "so do the two review instructions of CodeRabbit about tests and the comments that name a dropped test" | Add two sentences "Verify by a read of" to task 4.3: one for .coderabbit/instructions/no-test-of-text.md and one for .coderabbit/instructions/no-rust-for-text.md, each with what the file says after the change. |  |  | unmet-requirement |
| R-5 | plan-edges | should-fix | deviates-design | `mise run lint:actions` does not enforce the limits of the app token that the dropped test `the_limits_of_the_token` holds. A run of its zizmor command on edited copies of release-tap.yml passed with status 0 for another repository plus `permission-workflows: write`, and for no `repositories` line. It failed only with no `permission-` input at all. | design.md > D7: A tool takes the place of six tests — "\| `each_action_of_a_release_has_a_commit`, `the_limits_of_the_token` \| `mise run lint:actions` \|"; scope basis: design.md > D7: A tool takes the place of six tests — "\| `each_action_of_a_release_has_a_commit`, `the_limits_of_the_token` \| `mise run lint:actions` \|" | Move row 60 to `scripts/test_release_config.py` as `test_the_limits_of_the_token`, which compares the whole `with` of the token step in release-tap.yml. Take it out of D7 and correct the counts in proposal.md, table.md and task 2.2. If the owner keeps the drop, D7 and `## Not covered` must say that only review holds the repository and the extra permissions. |  | scope? in-change 0.71 | unmet-requirement |
| R-6 | plan-edges | should-fix | in-change | I5 speaks of each workflow of a release, but the tests to move read a fixed list of five files. A new `release-<name>.yml` that names a signing secret passes `test_one_job_names_the_secrets` and `test_one_step_names_the_key_of_the_app`. The new pattern `release*.yml` also skips the Rust check for that file. | design.md > Invariants — "I5: A workflow of a release shows its secrets to the two steps that need them, and to no other." | In task 2.2, say that `scripts/test_release_config.py` takes the workflows of a release from the glob `.github/workflows/release*.yml` and not from a list of names. Break it one time with a sixth file that names `secrets.MACOS_CERTIFICATES`, and see the test fail. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The new THEN step holds for each path of the list, but the Rust test to move leaves out the one path with a star in a file name, `.github/workflows/release*.yml`. Task 2.2 says that the moved test covers each path and does not name this case. A port as it is passes when that pattern matches no file. | specs/release/spec.md > Scenario: The files that start a dry run — "each path in that list names a file or a directory of the repository" | In task 2.2, say that the test reads the list from release-start.yml, fails for an empty list, and asks for at least one match of each pattern, `release*.yml` too. Name a pattern that matches no file as one of the edits that must fail. |  |  | false-test |
| R-8 | plan-fit | should-fix | in-change | D2 splits the release tests into files, and test_release_verify.py and test_release_sign.py both need the signing identifier. D3 shares only three fixtures, so the one Rust constant becomes several Python literals beside the one in test_homebrew_cask.py. | design.md > D3: The shared parts are fixtures in `conftest.py` — "`workflow` reads a workflow with the `BaseLoader` of PyYAML." | In D3 and task 1.1, name one fixture in scripts/conftest.py for the signing identifier. Use it in test_release_verify.py, test_release_sign.py and test_homebrew_cask.py. |  |  | drift |
| R-9 | plan-fit | should-fix | in-change | The two target names of a release are shared constants of one Rust file. D2 splits their users over several Python files, and the design names no shared place for them. | design.md > D2: One file for each task of a release, and two files for the configuration — "`release:crates`, `release:licenses` and `release:sbom`" | In D3, name one place for the target names, such as a fixture in scripts/conftest.py. Use it in the release test files for verify, licenses, sbom, sign and prove. |  | severity? suggestion 0.65 | drift |
| R-10 | plan-approach,plan-edges | suggestion | in-change | pap-5: D1 says that three moved tests check less than before, but a fourth does too. The Rust test one_path_list_decides_the_skip compares skippedPaths with a fixed list, and the moved one compares only the three copies. So the goal "apart from the three that D1 names" is not true.; ped-4: A pattern that is wrong in all three lists at once passes the moved `test_one_path_list_decides_the_skip`, while the Rust test of today also compares the list with fixed patterns. So a fourth moved test checks less than before, and neither D1 nor `## Not covered` says so. | design.md > D1: The approved table decides about each test — "Three moved tests check less than before." | pap-5: Name one_path_list_decides_the_skip in D1 as the fourth test that checks less, with the reason of task 4.1, and correct the number in the goal.; ped-4: Name row 13 in D1 as a fourth test that checks less, correct the count in the first goal, and list the equal but wrong pattern under `## Not covered` with review as its only guard. |  | severity? should-fix 0.66 |  |
| R-11 | plan-approach | suggestion | in-change | D9 lists four Contributing pages, but the decision page client-layers.md names two tests that rows 144 and 151 drop: tui_to_client_fails and client_to_rustls_fails. Only the general sentence of task 4.3 about pages that name a dropped test can find it. | design.md > D9: The pages and the instructions follow the change — "The pages about the build, the scripts, the review and the change notes state the longer list" | Name docs/src/content/docs/decisions/client-layers.md in D9 and in the Impact of proposal.md, and add a read check to task 4.3: the page names no dropped test. |  | severity? should-fix 0.78 |  |
| R-12 | plan-fit | note | in-change | The repository root expression already stands in several tests of scripts/, and the new test files need it too. D3 names no shared fixture for it, while the Rust tests had one helper. | scripts/test_release_tap.py:13 — "REPO = Path(__file__).resolve().parents[1]" | If D3 changes for the other shared values, add one repository-root fixture to scripts/conftest.py beside task_script. |  | severity? suggestion 0.64 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | c8d16a44d03608d251448b4f4fa6263fce171103 | 6730e47645f1c0e70cb6639a6fa8c16375ec2209e95638794dae70d8ef640ea3 | 4cc6cefa292f | changes-requested | 12 | 0 | 0 | 0 |  |

## Judge

judge: 24 questions, 0.001 USD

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

- plan-approach: pap-1 to pap-4 come from the rule of the intent map, which asks for a requirement or a read check for each item. The design and the tasks build each of these four parts, so an author who follows the tasks still makes what was asked.
- plan-approach: The intent list leaves out three bullets of the part "What the owner notices", because they only state effects of other items: the moved tests on Linux only in CI, the 87 rules with no test, and the pull request that runs no Rust job.
- plan-approach: The measurements of the design were not repeated, because this agent runs no command: the 741 of 2,512 files, the 37 seconds, and the runs of cargo-deny, dist, mise and PyYAML.
- plan-approach: The counts of table.md agree with the proposal: 87 tests go, 74 move, a tool checks 6 and 20 stay. The seven scenarios that go and the three that become one agree with the specs at head.
- plan-edges: I1: The three places hold one list of skipped paths \| enforced at the CI job hooks through scripts/test_config.py \| boundary test test_one_path_list_decides_the_skip, with one pattern less in one place (task 4.1)
- plan-edges: I2: The job rust is skipped only on a clear no \| enforced at .github/workflows/ci.yml, outputs of affected and the condition of rust \| boundary test test_ci_skips_rust_by_the_decision_only, for the missing answer
- plan-edges: I3: ci-ok needs each other job \| enforced at .github/workflows/ci.yml, needs of ci-ok \| boundary test test_ci_ok_covers_every_job
- plan-edges: I4: No Rust test opens a file under a skipped path \| enforced at the sparse checkout of the job rust \| boundary test none, with a stated reason. A search of the crates found no reader of a new skipped path outside the four files that go away
- plan-edges: I5: A workflow of a release shows its secrets to two steps only \| enforced at scripts/test_release_config.py \| boundary test for a sixth workflow: none, see ped-2
- plan-edges: I6: The app token is limited to homebrew-tap and to write contents \| enforced at none after the change, see ped-1 \| boundary test none
- plan-edges: I7: Each path of the two trigger lists names a file \| enforced at test_games_workflow_triggers and test_a_release_file_starts_a_dry_run \| boundary test for a glob with no match: none, see ped-3
- plan-edges: I8: mu-model and mu-client link none of the named crates, also through another crate \| enforced at crates/mu-cli/tests/workspace_boundary.rs \| boundary test ring_through_a_normal_edge_fails, which stays
- plan-edges: I9: The released mu-tui names only mu-config and mu-model of the workspace \| enforced at ALLOWED_EDGES in workspace_boundary.rs \| boundary tests real_workspace_has_no_violation and dev_edge_refuses_normal_dependency, which stay
- plan-edges: I10: A bad change note or a changelog edited by hand fails lint:changes \| enforced at mise.toml lint:changes \| boundary test test_the_notes_check_refuses_a_bad_tree, with the new changelog case
- plan-edges: I11: One copy of termina in the build \| enforced at deny.toml, deny-multiple-versions \| boundary test none needed: cargo-deny is a tool of others
- plan-edges: Probe: `zizmor --offline --no-progress .github/workflows/` of release 1.33.1 ran on four edited copies of release-tap.yml under the handoff directory. An action with a tag and no commit failed with status 14, so the drop of each_action_of_a_release_has_a_commit holds for this case.
- plan-edges: The probes of cargo-deny and of dist are taken from design.md and were not run again.
- plan-edges: Each renamed requirement keeps its text and each scenario that its Migration line does not drop: a comparison with the main specs showed it.
- plan-edges: The scenarios that tasks.md gives to review alone get no finding, because the tasks rules of the project allow it.
- plan-fit: pfi-3 is a third copy with severity note: no requirement, scenario or ask gives a basis for a blocker, and the kind allows only blocker or note. The design does not name it and no task collapses it.
- plan-fit: The rows of the Reuse section name fitting patterns: test_rust_check.py, test_release_tap.py, the VHS rule of renovate.json and the step scripts of hk.pkl all hold what the design says.
- plan-fit: The longer list of skipped paths extends the three existing copies and adds no new one; the test of row 13 compares them.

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
| openspec/changes/config-tests-to-pytest/design.md | 4380dde13df1d25ca10666f8e21a6b676c4a3789 |  |
| openspec/changes/config-tests-to-pytest/explore.md | 923203d62ee68134171c7697eab4fed01a7f8883 |  |
| openspec/changes/config-tests-to-pytest/proposal.md | 9c167d2f3c27a3e86a945b68b583a89b0133b906 |  |
| openspec/changes/config-tests-to-pytest/specs/client-connection/spec.md | 5f225dd69589c4381460efdaf709eb4e5226678e |  |
| openspec/changes/config-tests-to-pytest/specs/developer-workflow/spec.md | 280dadfdd01ed585adb509e7327b853cf86583de |  |
| openspec/changes/config-tests-to-pytest/specs/live-games/spec.md | 68dcce2de6d8aba29cd60f5d7ff75d6e107bebcb |  |
| openspec/changes/config-tests-to-pytest/specs/release/spec.md | f27aa1bb64dd0295ebacc0ba2023980c6e52403c |  |
| openspec/changes/config-tests-to-pytest/table.md | a0a81f2261a5bd16a6f446c5fd8504627d82309f |  |
| openspec/changes/config-tests-to-pytest/tasks.md | sha256:15d136d8a4583dc5bd93785064dd7aa60f6cd89233198ebaf962b878c899b3c6 |  |
