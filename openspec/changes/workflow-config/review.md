---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-15T01:22:08+00:00
head: 07c8702b22db705f338c5e114d46b6d35ac7f756
round: 1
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
| R-1 | plan-approach | blocker | in-change | D3 makes pre-commit an explicit hook, and by D3's own reading hk then keeps the top-level steps for the other hook names only. So fmt, lint:actions, lint:changes, lint:specs and test:audit stop running before a commit, but D2 claims they still run. No decision puts the top-level steps into the explicit pre-commit hook. The scenario 'The hook file wires the new checks' still passes with them gone. | specs/developer-workflow/spec.md > Requirement: Hooks call the tasks — "The steps before a commit SHALL call the `fmt` task, the `lint:actions` task, the `lint:changes` task, the `lint:specs` " | In D3, state that the explicit pre-commit hook holds the top-level steps and gitleaks, for example by amending the top-level steps. Add a check to task 1.1 that runs hk run pre-commit --plan and shows that fmt, lint:specs and test:audit are still in the hook. |  |  | wrong-behaviour |
| R-2 | plan-approach | blocker | in-change | No requirement states the context about the direction that the goal asks openspec/config.yaml to get. The one config requirement covers the design rules and the apply guidance only. | .openspec.yaml > goal — "about the direction. One server serves several surfaces. A native Mac app and a shared client" | Add a requirement and scenario: the context of openspec/config.yaml says that one server serves several surfaces, and that a native Mac app and a client core with no terminal are planned. A test in repo_config.rs decides it. |  |  | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | No requirement states the context about safety that the goal asks openspec/config.yaml to get: only the server writes configuration files and secrets, no password goes into a file, and examples and fixtures use made-up names. | .openspec.yaml > goal — "configuration files and secrets. No password goes into a file. The repository is public, so" | Add the safety context to the config requirement, with a scenario that the context names the page on stored data. A test in repo_config.rs decides it. |  | severity? should-fix 0.61 | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | No requirement carries the seam rule of contributing/workspace.md (a trait only when two or more implementations ship), or the change that D1 makes to the existing seam rule of openspec/config.yaml. | .openspec.yaml > goal — "In contributing/workspace.md, under Seams: a seam gets a trait only if two or more" | Add a requirement for the page rule, with a scenario that review alone decides, and say so in 'What enforces each rule'. Give the config seam rule a scenario that repo_config.rs decides. |  |  | unmet-requirement |
| R-5 | plan-approach | blocker | in-change | The goal asks for the client task to be documented. Only task 3.1 does this, and no requirement or decision says what the documentation states. | .openspec.yaml > goal — "client. Document the task." | Add a requirement that contributing/build.md documents the client task: what it builds, the older-server warning and the forced build. Say that review alone enforces it. |  | severity? should-fix 0.76 | unmet-requirement |
| R-6 | plan-approach | blocker | in-change | No requirement states the content of stored-data.md. The goal and the proposal ask for the planned migration run through mu doctor, with a verb of its own and no names, and for the migration rule items. The only scenario checks that the file exists. | .openspec.yaml > goal — "Later decision of the owner (issue 256): `mu doctor` finds the migration state of stored data" | Add a requirement that stored-data.md states the migration rule and the planned mu doctor run, with no verb names. The rule covers what a design names, no downgrade, and the start at version 0.1.0. Say that review alone enforces it. |  |  | unmet-requirement |
| R-7 | plan-approach | blocker | in-change | No requirement carries the rule that the proposal adds to the diagram page. The scenario 'The pages exist' already holds at head, because diagrams.md exists and holds only the older rule about altered architecture. | proposal.md > What Changes — "The diagram page states that a change that builds a planned part of the target architecture" | Add a requirement that diagrams.md states the rule for planned parts of the target architecture, covering the model and the diagrams. Say that review alone enforces it. |  | severity? should-fix 0.64 | unmet-requirement |
| R-8 | plan-approach | blocker | in-change | The goal asks the apply guidance to say that the issue of a change is a sub-issue of the phase plan, and the proposal repeats this. The requirement names only changie new and kind:change, and D1 says nothing about the apply guidance. | .openspec.yaml > goal — "sub-issue of the phase plan." | Add to the requirement and its scenario that the apply guidance names the sub-issue of the plan issue and points to contributing/openspec. Name the apply guidance in D1. |  | severity? should-fix 0.85 | unmet-requirement |
| R-9 | plan-approach | should-fix | in-change | D6 matches the line 'build: different' with one space. At head, mu server status prints 'build:' and then three spaces, so a literal match of the D6 text never warns. | design.md > D6: The client task warns about an older server — "for the line `build: different`, prints that the server runs" | In D6, write the line as it is printed, 'build:' and three spaces then 'different', or say that the match accepts any run of spaces. |  |  | wrong-behaviour |
| R-10 | plan-edges | should-fix | in-change | The stamp of D5 compares 'the identity', but no planned test changes the identity that security resolves while MU_SIGN_IDENTITY stays unset. A stamp of the raw variable keeps an unsigned build after a certificate is added, and reports it as up to date. | specs/developer-workflow/spec.md > Requirement: One task builds mu for use — "IF the binary that cargo built and the signing identity are the same as at the last placement" | State in D5 that the stamp holds the resolved identity, after the security lookup. Add to build_task.rs a case of build_task_places_a_changed_build: first run with the stand-in security printing NO_IDENTITY, second run with ONE_IDENTITY and MU_SIGN_IDENTITY unset; assert one codesign call and target/local/mu == 'new signed'. |  |  | wrong-behaviour |
| R-11 | plan-edges | should-fix | in-change | D5 writes the stamp after the rename to target/local/mu. If that write fails, the set -eu script fails with the new file already in place, against the requirement that a failed step keeps the older file. No task handles or tests that step. | specs/developer-workflow/spec.md > Requirement: One task builds mu for use — "IF a step of the task fails, THEN the task SHALL fail and SHALL keep the older file at that path." | Choose one of two fixes in D5. Make the stamp write after the rename non-fatal, with a warning on stderr; a missing stamp only costs a rebuild on the next run. Or list a failed stamp write under Not covered. If you take the first, add a case to build_task_keeps_the_older_mu_after_a_failure: target/local-mu.stamp is a directory, the run succeeds, and the next run places the build again. |  |  | unmet-requirement |
| R-12 | plan-edges | should-fix | in-change | D5 names no guard against an empty checksum. In a probe under the test PATH /usr/bin:/bin, sha256sum (at /sbin on this Mac) was missing. sum="$(sha256sum built \| cut ...)" gave an empty value under set -eu, and the second run said 'up to date' after the built file changed. | design.md > D5: The build task skips an unchanged build — "If all are the same, it says on stderr that `target/local/mu` is up to date and exits with status 0." | In D5, compute each checksum in its own assignment with no pipeline, and fail the task when a value is empty. Name the checksum command, for example cksum, which is in /usr/bin on macOS and Linux. Add a build_task.rs case where a stand-in for that command exits 1 after one run: the run fails, and target/local/mu stays 'new signed'. |  | severity? blocker 0.60 | wrong-behaviour |
| R-13 | plan-edges | should-fix | in-change | The scenario has four WHEN branches: another build, another identity, a changed target/local/mu and a deleted one. Task 2.1 names one test, build_task_places_a_changed_build, and lists none of them. The deleted-file branch takes the checksum of a missing file under set -eu. | specs/developer-workflow/spec.md > Scenario: A change places a new build — "or `target/local/mu` was changed or deleted" | In task 2.1, name a loop over the four branches in build_task_places_a_changed_build: cargo writes 'other', MU_SIGN_IDENTITY=AB12, target/local/mu overwritten with 'edited', and target/local/mu removed. Each asserts success, a second codesign call and the expected placed text. |  |  | false-test |
| R-14 | plan-edges | should-fix | in-change | D6 gives the client task a run list of two commands. The helper task_script that the design reuses refuses a run list. So the planned test cannot run the whole task as mise does, and cannot prove that no command of the list sends server restart or server stop (I2). | design.md > D6: The client task warns about an older server — "Its run list has two commands, and mise passes the arguments of the" | In task 2.2, plan a helper in support/mod.rs that returns each command of a run list. client_task.rs runs those commands in order, with the task arguments added to the last one, against the logging stand-in for target/local/mu. Assert that the log holds 'server\|status' and then 'client\|<args>', and has no restart or stop entry. |  |  | false-test |
| R-15 | plan-edges | should-fix | in-change | D3 depends on gitleaks being in the explicit pre-commit hook with scan staged. As a top-level step it passes in hk check --all with no scan. Task 1.2 extends hook_gaps but plans no negative case for gitleaks as a top-level step, or without scan staged. | design.md > D3: The secret scan is in an explicit `pre-commit` hook — "A top-level step would also run in `hk check --all`, where nothing is staged, so it would pass with no scan." | In hooks_call_the_tasks, add cases that hook_gaps must report: the gitleaks builtin in the top-level steps and not in the pre-commit block, and the gitleaks builtin in pre-commit with no scan = "staged". Do the same for docs:check outside the pre-push block. |  |  | false-test |
| R-16 | plan-edges | should-fix | in-change | Task 3.2 covers the scenario 'The pages exist' with the test openspec_rules_point_to_pages, which by its name reads only openspec/config.yaml. No step asserts that stored-data.md and diagrams.md exist. | specs/developer-workflow/spec.md > Scenario: The pages exist — "the files `stored-data.md` and `diagrams.md` exist" | State in task 3.2 that openspec_rules_point_to_pages also asserts repo_root().join("docs/src/content/docs/contributing/stored-data.md").is_file(), and the same for diagrams.md, as design_rules_cover_spikes reads spikes.md. |  |  | unmet-requirement |
| R-17 | plan-fit | should-fix | in-change | The Reuse row says the tests of the client task reuse Workspace, but Workspace is private to build_task.rs, a separate test crate. client_task.rs can only copy it, and no task moves it. | design.md > Reuse — "`Workspace` and its stand-ins in `crates/mu-cli/tests/build_task.rs`, and `task_script` and" | Add to task 2.1 or 2.2 a step that moves the stand-in machinery of Workspace (new, tool, path, calls, and a task-neutral run) into crates/mu-cli/tests/support/mod.rs. Both build_task.rs and client_task.rs then use it. Say so in D6 or Reuse. |  |  | drift |
| R-18 | plan-edges | suggestion | in-change | mu server status also prints 'build:   unknown' when a binary mark cannot be read. D6 warns only for different. No scenario and no Not covered item says what the client task does for unknown. | crates/mu-cli/src/server_control.rs:287 — ""unknown"" | Add 'build:   unknown' to the stand-in cases of the scenario 'A server of the same build, or no server', or list it under Not covered of design.md. |  |  |  |
| R-19 | plan-edges | suggestion | in-change | The requirement passes the arguments of the task to the client, but no scenario tests an argument. The static scenario reads only the text of the last command, so an argument with a space or a leading dash is not covered. | specs/developer-workflow/spec.md > Requirement: One task starts the client — "starts `target/local/mu client` with the arguments of the task" | Add a client_task.rs case with the arguments 'a b' and '--flag'. Assert that the logging stand-in receives them as two arguments, or list argument passing under Not covered as mise behaviour. |  | severity? should-fix 0.83 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 07c8702b22db705f338c5e114d46b6d35ac7f756 | 8248be87cfd364079da506839601ceb4e7cb7d194b50528699afdec7d01a7946 | 3ec929c128a1 | changes-requested | 19 | 0 | 0 | 0 |  |

## Judge

judge: 38 questions, 0.002 USD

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

- plan-approach: No local copy of the hk 2.16.0 documentation was found. So pap-1 rests on D3's own statement about explicit hooks and is graded 0.6.
- plan-approach: The scenario 'A server of an older build' uses the printed spacing 'build:   different', so its test would catch pap-9 at implementation.
- plan-approach: The facts checked at head hold: mu server status exits 3 with no server, restart refuses live worlds without --force, the server records its binary mark at start, model:check reads ../architecture, and CI runs hooks:check (hk check --all) in the hooks job.
- plan-approach: Goal part 1 (the migration design rule) is mapped to the config requirement for the pointer only. pap-6 covers the rule text that no requirement states.
- plan-edges: I1: A failed build keeps the older target/local/mu and leaves no other file in target/local \| enforced at the order of the build script in mise.toml, stamp written last \| boundary test build_task_keeps_the_older_mu_after_a_failure (existing, fresh workspace only; see ped-2, ped-3)
- plan-edges: I2: The client task never restarts or stops a server \| enforced at the client script in mise.toml (new) \| boundary test the scenario 'A server of an older build' in client_task.rs (see ped-5)
- plan-edges: I3: No check task signs or runs mise \| enforced at the depends of the check task \| boundary test checks_sign_nothing (existing, with negative cases)
- plan-edges: I4: The stamp holds the resolved identity, and no checksum is empty \| enforced at none \| boundary test none (ped-1, ped-3)
- plan-edges: I5: gitleaks runs only in the explicit pre-commit hook with scan staged \| enforced at hk.pkl \| boundary test none planned (ped-6). Probe: hk 2.16.0 merges top-level steps into an explicit pre-commit hook, and hk check --all does not run it, so D3 holds
- plan-edges: I6: docs:check runs before a push only when the pushed commits change docs/ or architecture/ \| enforced at the hk pre-push glob \| boundary test none: review alone, as design.md states. Probe with a local bare remote: the step ran for a new branch with a docs change and for an existing branch with a docs change, and was skipped for a code-only push
- plan-edges: I7: lint:specs checks the specs and not the changes \| enforced at openspec validate --specs --strict \| boundary test task 1.1 run. Probe with openspec 2.4.0 on a copy: the repository specs pass (36 of 36), a broken draft change does not fail it, and a spec with no scenario fails it with exit 1
- plan-edges: Probe for test:audit with Python 3.13: unittest discover on an empty directory exits 5 (NO TESTS RAN), and a directory given as a positional name fails. The zero-tests guard needs a pinned Python of 3.12 or later, and the task must use discover -s. The pinned release is not named.
- plan-edges: Not raised: the openspec_rules_point_to_pages scenario has no planned negative case for two rules that each hold half of the required texts, which design_rules_cover_spikes has for the spikes rule.
- plan-edges: The scenario 'The specs of the repository pass' is proven by the run of task 1.1 (Covers: none) and CI. The covering task 1.2 reads only mise.toml.
- plan-fit: Other Reuse rows hold: hook_gaps, hook_block, task_of, commands_of exist in repo_config.rs; hk builtins and existing `mise run` step pattern in hk.pkl match the planned steps; the audit tests already document `python3 -m unittest discover` so test:audit reuses that command.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: Hooks call the tasks"],"The steps before a commit SHALL call the `fmt` task, the `lint:actions` task, the `lint:changes` task, the `lint:specs` task and the `test:audit` task."] |  |  |  |  |  | D3 makes pre-commit an explicit hook, and by D3's own reading hk then keeps the top-level steps for the other hook names only. So fmt, lint:actions, lint:changes, lint:specs and test:audit stop running before a commit, but D2 claims they still run. No decision puts the top-level steps into the explicit pre-commit hook. The scenario 'The hook file wires the new checks' still passes with them gone. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"about the direction. One server serves several surfaces. A native Mac app and a shared client"] |  |  |  |  |  | No requirement states the context about the direction that the goal asks openspec/config.yaml to get. The one config requirement covers the design rules and the apply guidance only. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"configuration files and secrets. No password goes into a file. The repository is public, so"] |  |  |  |  | severity? should-fix 0.61 | No requirement states the context about safety that the goal asks openspec/config.yaml to get: only the server writes configuration files and secrets, no password goes into a file, and examples and fixtures use made-up names. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"In contributing/workspace.md, under Seams: a seam gets a trait only if two or more"] |  |  |  |  |  | No requirement carries the seam rule of contributing/workspace.md (a trait only when two or more implementations ship), or the change that D1 makes to the existing seam rule of openspec/config.yaml. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"client. Document the task."] |  |  |  |  | severity? should-fix 0.76 | The goal asks for the client task to be documented. Only task 3.1 does this, and no requirement or decision says what the documentation states. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"Later decision of the owner (issue 256): `mu doctor` finds the migration state of stored data"] |  |  |  |  |  | No requirement states the content of stored-data.md. The goal and the proposal ask for the planned migration run through mu doctor, with a verb of its own and no names, and for the migration rule items. The only scenario checks that the file exists. |
| R-7 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The diagram page states that a change that builds a planned part of the target architecture"] |  |  |  |  | severity? should-fix 0.64 | No requirement carries the rule that the proposal adds to the diagram page. The scenario 'The pages exist' already holds at head, because diagrams.md exists and holds only the older rule about altered architecture. |
| R-8 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"sub-issue of the phase plan."] |  |  |  |  | severity? should-fix 0.85 | The goal asks the apply guidance to say that the issue of a change is a sub-issue of the phase plan, and the proposal repeats this. The requirement names only changie new and kind:change, and D1 says nothing about the apply guidance. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The client task warns about an older server"],"for the line `build: different`, prints that the server runs"] |  |  |  |  |  | D6 matches the line 'build: different' with one space. At head, mu server status prints 'build:' and then three spaces, so a literal match of the D6 text never warns. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: One task builds mu for use"],"IF the binary that cargo built and the signing identity are the same as at the last placement"] |  |  |  |  |  | The stamp of D5 compares 'the identity', but no planned test changes the identity that security resolves while MU_SIGN_IDENTITY stays unset. A stamp of the raw variable keeps an unsigned build after a certificate is added, and reports it as up to date. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: One task builds mu for use"],"IF a step of the task fails, THEN the task SHALL fail and SHALL keep the older file at that path."] |  |  |  |  |  | D5 writes the stamp after the rename to target/local/mu. If that write fails, the set -eu script fails with the new file already in place, against the requirement that a failed step keeps the older file. No task handles or tests that step. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The build task skips an unchanged build"],"If all are the same, it says on stderr that `target/local/mu` is up to date and exits with status 0."] |  |  |  |  | severity? blocker 0.60 | D5 names no guard against an empty checksum. In a probe under the test PATH /usr/bin:/bin, sha256sum (at /sbin on this Mac) was missing. sum="$(sha256sum built \| cut ...)" gave an empty value under set -eu, and the second run said 'up to date' after the built file changed. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A change places a new build"],"or `target/local/mu` was changed or deleted"] |  |  |  |  |  | The scenario has four WHEN branches: another build, another identity, a changed target/local/mu and a deleted one. Task 2.1 names one test, build_task_places_a_changed_build, and lists none of them. The deleted-file branch takes the checksum of a missing file under set -eu. |
| R-14 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D6: The client task warns about an older server"],"Its run list has two commands, and mise passes the arguments of the"] |  |  |  |  |  | D6 gives the client task a run list of two commands. The helper task_script that the design reuses refuses a run list. So the planned test cannot run the whole task as mise does, and cannot prove that no command of the list sends server restart or server stop (I2). |
| R-15 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The secret scan is in an explicit `pre-commit` hook"],"A top-level step would also run in `hk check --all`, where nothing is staged, so it would pass with no scan."] |  |  |  |  |  | D3 depends on gitleaks being in the explicit pre-commit hook with scan staged. As a top-level step it passes in hk check --all with no scan. Task 1.2 extends hook_gaps but plans no negative case for gitleaks as a top-level step, or without scan staged. |
| R-16 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: The pages exist"],"the files `stored-data.md` and `diagrams.md` exist"] |  |  |  |  |  | Task 3.2 covers the scenario 'The pages exist' with the test openspec_rules_point_to_pages, which by its name reads only openspec/config.yaml. No step asserts that stored-data.md and diagrams.md exist. |
| R-17 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`Workspace` and its stand-ins in `crates/mu-cli/tests/build_task.rs`, and `task_script` and"] |  |  |  |  |  | The Reuse row says the tests of the client task reuse Workspace, but Workspace is private to build_task.rs, a separate test crate. client_task.rs can only copy it, and no task moves it. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-cli/src/server_control.rs",287] |  |  |  |  |  | mu server status also prints 'build:   unknown' when a binary mark cannot be read. D6 warns only for different. No scenario and no Not covered item says what the client task does for unknown. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Requirement: One task starts the client"],"starts `target/local/mu client` with the arguments of the task"] |  |  |  |  | severity? should-fix 0.83 | The requirement passes the arguments of the task to the client, but no scenario tests an argument. The static scenario reads only the text of the last command, so an argument with a space or a leading dash is not covered. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/workflow-config/.openspec.yaml | 45a01ff3fd74dd75a2bdc5e7781c3d5b1ec99e77 |  |
| openspec/changes/workflow-config/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/workflow-config/design.md | 0e8fb507340bf5eee626ac8851a6143ccfef1c3f |  |
| openspec/changes/workflow-config/proposal.md | 2f025c601a419ffe83ac703890999eccaba13ac9 |  |
| openspec/changes/workflow-config/specs/developer-workflow/spec.md | 6e5b789c547cccf7dc795c64854daafd2e580b49 |  |
| openspec/changes/workflow-config/tasks.md | sha256:2255dc71bd6734131e668a79c06100e9eb91684218a680a8b73b08da52538046 |  |
