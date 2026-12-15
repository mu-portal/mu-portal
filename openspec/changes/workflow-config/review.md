---
verdict: approve
phase: plan
reviewed_at: 2026-12-15T01:23:31+00:00
head: 2a8b8ad8d2004b5c83afc020e4beed40d1879faf
round: 2
next_id: 20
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
| openspec/config.yaml: a design rule for migrations of stored data (migration, library, journal copy, test with old data; no downgrade; from 0.1.0) | goal | The OpenSpec rules point to the pages that own them |
| about the direction. One server serves several surfaces. A native Mac app and a shared client | goal | none |
| configuration files and secrets. No password goes into a file. The repository is public, so | goal | none |
| openspec/config.yaml: apply guidance (changie new for a visible change; issue labelled kind:change and a sub-issue of the phase plan) | goal | The OpenSpec rules point to the pages that own them |
| openspec/config.yaml: a design rule that a change building a planned part of the target architecture updates the model and the diagrams | goal | The OpenSpec rules point to the pages that own them |
| Do not copy a rule a Contributing page owns; the configuration points to the page; the migration rule gets a Contributing page | goal | The OpenSpec rules point to the pages that own them |
| In contributing/workspace.md, under Seams: a seam gets a trait only if two or more | goal | none |
| Hooks and mise.toml: a step that runs openspec validate --specs, with the OpenSpec CLI pinned | goal | Hooks call the tasks; The specs are validated |
| Hooks: mise run docs:check before a push that changes docs/ or architecture/ | goal | Hooks call the tasks |
| Hooks: a secret scan before each commit, such as gitleaks | goal | Hooks call the tasks; Secrets are scanned before a commit |
| The tests of the tracking audit run in a task, a hook and CI | goal | Hooks call the tasks; The tests of the tracking audit run |
| A new task such as mise run client that builds mu only if necessary and starts the signed client from target/local/mu; examine how build signs and how an older server acts with a new client | goal | One task starts the client; One task builds mu for use |
| client. Document the task. | goal | none |
| Later decision of the owner (issue 256): `mu doctor` finds the migration state of stored data | goal | none |
| `openspec/config.yaml` gets context about the direction and about safety, two design rules (stored data, and planned parts of the target architecture), and apply guidance for the change note and the place of the issue in the phase plan. Each entry points to the page that owns the rule, and restates no rule. | what-changes | The OpenSpec rules point to the pages that own them |
| A new Contributing page, "Stored data and safety", owns the rules for stored data: who writes it, that no password goes into a file, the made-up names of the public repository, and the migration rule from version 0.1.0. It states the planned way a migration runs through mu doctor and a verb of its own, with no verb named. | what-changes | The OpenSpec rules point to the pages that own them |
| The diagram page states that a change that builds a planned part of the target architecture updates the model and the diagrams. | what-changes | none |
| The workspace page gets a rule under Seams: a seam gets a trait only if two or more implementations ship. | what-changes | none |
| New tasks: `lint:specs` validates the specs with the pinned OpenSpec CLI, `test:audit` runs the tests of the tracking audit, and `client` builds `mu` if needed and starts the client. | what-changes | The specs are validated; The tests of the tracking audit run; One task starts the client |
| The hooks: before a commit, a secret scan of the staged content, the spec check for a change under `openspec/`, and the audit tests for a change of the audit skill. Before a push that changes `docs/` or `architecture/`, `mise run docs:check`. CI runs the two new checks through the existing `hooks` job. | what-changes | Hooks call the tasks; Secrets are scanned before a commit; The specs are validated; The tests of the tracking audit run |
| The `build` task leaves `target/local/mu` alone when the binary that cargo built and the signing identity are the same as at the last placement. So a running server still reports `build: same`, and no signature dialog opens. | what-changes | One task builds mu for use |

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
| 1 | plan | pass | 07c8702b22db705f338c5e114d46b6d35ac7f756 | 8248be87cfd364079da506839601ceb4e7cb7d194b50528699afdec7d01a7946 | 3ec929c128a1 | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 2a8b8ad8d2004b5c83afc020e4beed40d1879faf | 87331bf7e3b856d320b182f6b1666e87e0338d107cb59c7a2de827923e856cd0 | 09d2fba4cef8 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: Hooks call the tasks"],"The steps before a commit SHALL call the `fmt` task, the `lint:actions` task, the `lint:changes` task, the `lint:specs` task and the `test:audit` task."] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | D3 makes pre-commit an explicit hook, and by D3's own reading hk then keeps the top-level steps for the other hook names only. So fmt, lint:actions, lint:changes, lint:specs and test:audit stop running before a commit, but D2 claims they still run. No decision puts the top-level steps into the explicit pre-commit hook. The scenario 'The hook file wires the new checks' still passes with them gone. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"about the direction. One server serves several surfaces. A native Mac app and a shared client"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | No requirement states the context about the direction that the goal asks openspec/config.yaml to get. The one config requirement covers the design rules and the apply guidance only. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"configuration files and secrets. No password goes into a file. The repository is public, so"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? should-fix 0.61 | No requirement states the context about safety that the goal asks openspec/config.yaml to get: only the server writes configuration files and secrets, no password goes into a file, and examples and fixtures use made-up names. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"In contributing/workspace.md, under Seams: a seam gets a trait only if two or more"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | No requirement carries the seam rule of contributing/workspace.md (a trait only when two or more implementations ship), or the change that D1 makes to the existing seam rule of openspec/config.yaml. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"client. Document the task."] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? should-fix 0.76 | The goal asks for the client task to be documented. Only task 3.1 does this, and no requirement or decision says what the documentation states. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"Later decision of the owner (issue 256): `mu doctor` finds the migration state of stored data"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | No requirement states the content of stored-data.md. The goal and the proposal ask for the planned migration run through mu doctor, with a verb of its own and no names, and for the migration rule items. The only scenario checks that the file exists. |
| R-7 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The diagram page states that a change that builds a planned part of the target architecture"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? should-fix 0.64 | No requirement carries the rule that the proposal adds to the diagram page. The scenario 'The pages exist' already holds at head, because diagrams.md exists and holds only the older rule about altered architecture. |
| R-8 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"sub-issue of the phase plan."] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? should-fix 0.85 | The goal asks the apply guidance to say that the issue of a change is a sub-issue of the phase plan, and the proposal repeats this. The requirement names only changie new and kind:change, and D1 says nothing about the apply guidance. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The client task warns about an older server"],"for the line `build: different`, prints that the server runs"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | D6 matches the line 'build: different' with one space. At head, mu server status prints 'build:' and then three spaces, so a literal match of the D6 text never warns. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: One task builds mu for use"],"IF the binary that cargo built and the signing identity are the same as at the last placement"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | The stamp of D5 compares 'the identity', but no planned test changes the identity that security resolves while MU_SIGN_IDENTITY stays unset. A stamp of the raw variable keeps an unsigned build after a certificate is added, and reports it as up to date. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: One task builds mu for use"],"IF a step of the task fails, THEN the task SHALL fail and SHALL keep the older file at that path."] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | D5 writes the stamp after the rename to target/local/mu. If that write fails, the set -eu script fails with the new file already in place, against the requirement that a failed step keeps the older file. No task handles or tests that step. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The build task skips an unchanged build"],"If all are the same, it says on stderr that `target/local/mu` is up to date and exits with status 0."] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? blocker 0.60 | D5 names no guard against an empty checksum. In a probe under the test PATH /usr/bin:/bin, sha256sum (at /sbin on this Mac) was missing. sum="$(sha256sum built \| cut ...)" gave an empty value under set -eu, and the second run said 'up to date' after the built file changed. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A change places a new build"],"or `target/local/mu` was changed or deleted"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | The scenario has four WHEN branches: another build, another identity, a changed target/local/mu and a deleted one. Task 2.1 names one test, build_task_places_a_changed_build, and lists none of them. The deleted-file branch takes the checksum of a missing file under set -eu. |
| R-14 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D6: The client task warns about an older server"],"Its run list has two commands, and mise passes the arguments of the"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | D6 gives the client task a run list of two commands. The helper task_script that the design reuses refuses a run list. So the planned test cannot run the whole task as mise does, and cannot prove that no command of the list sends server restart or server stop (I2). |
| R-15 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The secret scan is in an explicit `pre-commit` hook"],"A top-level step would also run in `hk check --all`, where nothing is staged, so it would pass with no scan."] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | D3 depends on gitleaks being in the explicit pre-commit hook with scan staged. As a top-level step it passes in hk check --all with no scan. Task 1.2 extends hook_gaps but plans no negative case for gitleaks as a top-level step, or without scan staged. |
| R-16 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: The pages exist"],"the files `stored-data.md` and `diagrams.md` exist"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | Task 3.2 covers the scenario 'The pages exist' with the test openspec_rules_point_to_pages, which by its name reads only openspec/config.yaml. No step asserts that stored-data.md and diagrams.md exist. |
| R-17 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`Workspace` and its stand-ins in `crates/mu-cli/tests/build_task.rs`, and `task_script` and"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | The Reuse row says the tests of the client task reuse Workspace, but Workspace is private to build_task.rs, a separate test crate. client_task.rs can only copy it, and no task moves it. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-cli/src/server_control.rs",287] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | mu server status also prints 'build:   unknown' when a binary mark cannot be read. D6 warns only for different. No scenario and no Not covered item says what the client task does for unknown. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Requirement: One task starts the client"],"starts `target/local/mu client` with the arguments of the task"] | fixed | 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? should-fix 0.83 | The requirement passes the arguments of the task to the client, but no scenario tests an argument. The static scenario reads only the text of the last command, so an argument with a space or a leading dash is not covered. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/workflow-config/.openspec.yaml | c9678acbdac07a9dbe0184f73ab651572a7e4b4a |  |
| openspec/changes/workflow-config/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/workflow-config/design.md | 6f2aab9ac98b12f8470b17a3e611f69b539dea08 |  |
| openspec/changes/workflow-config/proposal.md | 33ff9759c094e9576b364273d2558ab651bfe96b |  |
| openspec/changes/workflow-config/specs/developer-workflow/spec.md | 60b8bc3a941e16d7faef39128f598801fbf64f20 |  |
| openspec/changes/workflow-config/tasks.md | sha256:d3bbd6bcc436058d52f922ce839e75f8a4ad47fb71c196eb4a5be34d899cf4d3 |  |
