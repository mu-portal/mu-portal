---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-15T01:54:03+00:00
head: b42d037fe1024fed7ae179bec9990bb78a26def0
round: 5
next_id: 26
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
| R-21 | verify | should-fix | in-change | covered row 'The specs of the repository pass' has no verification run | review > not-run — "The specs of the repository pass" | run the covering test and record it in verification-runs.txt | regression |  | unmet-requirement |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-23 | verify | blocker | the requirement 'The OpenSpec rules point to the pages that own them' is PARTIAL: The code holds the whole sentence: openspec/config.yaml:70-73 hold the seam rule with two shipped implementations and the rules on stored data, the target architecture and telemetry, and the five pages exist. Neither scenario has a test that fails without its behavior; design.md assigns both to review alone. | review > requirement — "The OpenSpec rules point to the pages that own them" |
| R-24 | verify | blocker | the requirement 'The OpenSpec context and apply guidance point to the pages' is PARTIAL: The code holds the whole sentence: the context names surfaces, the planned Mac app and client core, architecture/target, made-up names and contributing/stored-data, and the apply guidance names changie new, kind:change, sub-issue and contributing/openspec. Neither scenario has a test; design.md assigns both to review alone. | review > requirement — "The OpenSpec context and apply guidance point to the pages" |
| R-25 | verify | blocker | the requirement 'The pages state the agreed rules' is PARTIAL: The pages hold every rule that the sentence names, at stored-data.md:10-35, diagrams.md:23, workspace.md:70, build.md:88-102 and telemetry.md:52-56. Neither scenario has a test, and the project context forbids a test that reads the prose of a page, so only a decision on the spec can raise the grade. | review > requirement — "The pages state the agreed rules" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-23 | blocker | accepted | The operator chose review alone for the configuration rules and the pages, because a test of their words checks wording, not behavior, and the project context forbids tests of page prose. |  |
| R-24 | blocker | accepted | The operator chose review alone for the configuration rules and the pages, because a test of their words checks wording, not behavior, and the project context forbids tests of page prose. |  |
| R-25 | blocker | accepted | The operator chose review alone for the configuration rules and the pages, because a test of their words checks wording, not behavior, and the project context forbids tests of page prose. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 07c8702b22db705f338c5e114d46b6d35ac7f756 | 8248be87cfd364079da506839601ceb4e7cb7d194b50528699afdec7d01a7946 | 3ec929c128a1 | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 2a8b8ad8d2004b5c83afc020e4beed40d1879faf | 87331bf7e3b856d320b182f6b1666e87e0338d107cb59c7a2de827923e856cd0 | 09d2fba4cef8 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | eabeccddb9955567b93a2d36fd0aa63c61d5218b | 2d7c2d4f465e4fd026b97106e34a9708f2e98cfbdb7271a223bc947b86522e0c | d6e37d46ad34 | changes-requested | 6 | 0 | 0 | 19 |  |
| 4 | implementation | retry | bd243b1909f403d80f4786c4010d9ce3175d6659 | b338087a6f132d35ee16775c80f61c6dab73b221661a2af656f36139b4ba654d | d6e37d46ad34 | changes-requested | 0 | 3 | 2 | 1 |  |
| 5 | implementation | retry | b42d037fe1024fed7ae179bec9990bb78a26def0 | b338087a6f132d35ee16775c80f61c6dab73b221661a2af656f36139b4ba654d | d6e37d46ad34 | approve-with-notes | 0 | 3 | 1 | 1 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Hooks call the tasks | MET | hk.pkl:28 — "check = "mise run lint:specs""; hk.pkl:41 — "["secrets"] = (Builtins.gitleaks) { scan = "staged" }"; hk.pkl:58 — "glob = List("docs/**", "architecture/**")"; crates/mu-cli/tests/repo_config.rs:1028 — "assert_eq!(hook_gaps(&repo_file("hk.pkl")), none);"; crates/mu-cli/tests/repo_config.rs:1085 — ""the scan as a top-level step","; crates/mu-cli/tests/repo_config.rs:488 — "if steps.contains("Builtins.gitleaks")" |  | 5 |
| One task builds mu for use | MET | mise.toml:59 — "if [ -n "$placed" ] && [ "$last" = "$stamp $placed" ]; then"; mise.toml:75 — "if [ -z "$placed" ] \|\| ! printf '%s\\n' "$stamp $placed" > target/local-mu.stamp; then"; crates/mu-cli/tests/build_task.rs:214 — "assert_eq!(workspace.placed_at(), first);"; crates/mu-cli/tests/build_task.rs:259 — "assert_eq!(workspace.calls("codesign").len(), signed + 1, "{case}");"; crates/mu-cli/tests/build_task.rs:275 — "assert_eq!(workspace.placed(), "new signed");" |  | 3 |
| The specs are validated | MET | mise.toml:176 — "run = "openspec validate --specs --strict --no-interactive""; mise.toml:17 — ""npm:@fission-ai/openspec" = "2.4.1""; crates/mu-cli/tests/repo_config.rs:1327 — "assert!(specs_task_holds(&mise));"; hk.pkl:27 — "glob = "openspec/**"" |  | 3 |
| The tests of the tracking audit run | MET | mise.toml:180 — "run = "python -m unittest discover -s .agents/skills/tracking-audit""; mise.toml:20 — "python = "3.14.11""; crates/mu-cli/tests/repo_config.rs:1350 — "assert!(audit_task_holds(&mise));" |  | 3 |
| Secrets are scanned before a commit | MET | mise.toml:14 — "gitleaks = "8.30.1""; hk.pkl:41 — "["secrets"] = (Builtins.gitleaks) { scan = "staged" }"; crates/mu-cli/tests/repo_config.rs:1365 — "assert!(pins_tool(&mise, "gitleaks"));" |  | 3 |
| One task starts the client | MET | mise.toml:83 — "depends = ["build"]"; mise.toml:87 — "if printf '%s\\n' "$status" \| grep -Eq '^build: +different$'; then"; crates/mu-cli/tests/client_task.rs:70 — "assert_eq!(calls, [vec!["server", "status"], vec!["client"]]);"; crates/mu-cli/tests/client_task.rs:88 — "assert_eq!(all_stderr(&outputs), "", "{status}");" |  | 3 |
| The OpenSpec rules point to the pages that own them | PARTIAL | openspec/config.yaml:71 — "If the change alters the format of stored data, name the migration, the library, the copy of the journal and the test wi"; openspec/config.yaml:70 — "For each new trait at a seam and each new implementation of one, name its contract tests and its two shipped implementat"; design.md > What enforces each rule — "\| Config rules point to pages \| Review alone." | The code holds the whole sentence: openspec/config.yaml:70-73 hold the seam rule with two shipped implementations and the rules on stored data, the target architecture and telemetry, and the five pages exist. Neither scenario has a test that fails without its behavior; design.md assigns both to review alone. | 5 |
| The OpenSpec context and apply guidance point to the pages | PARTIAL | openspec/config.yaml:11 — "Direction: one server serves several surfaces. A surface is one client of"; openspec/config.yaml:17 — "Safety: the page `docs/src/content/docs/contributing/stored-data.md` owns"; openspec/config.yaml:83 — "The issue of the change has the label `kind:change` and is a sub-issue of the plan issue of its phase, as the page contr"; design.md > What enforces each rule — "\| Config rules point to pages \| Review alone." | The code holds the whole sentence: the context names surfaces, the planned Mac app and client core, architecture/target, made-up names and contributing/stored-data, and the apply guidance names changie new, kind:change, sub-issue and contributing/openspec. Neither scenario has a test; design.md assigns both to review alone. | 5 |
| The pages state the agreed rules | PARTIAL | docs/src/content/docs/contributing/stored-data.md:35 — "The migrations also get a verb or verbs of their own, so a player can run them with no `doctor`."; docs/src/content/docs/contributing/diagrams.md:23 — "If a change builds a planned part of the [target architecture](/architecture/target/), it updates the model and the diag"; docs/src/content/docs/contributing/workspace.md:70 — "A seam gets a trait only if two or more implementations of it ship in `mu`."; docs/src/content/docs/decisions/telemetry.md:56 — "A hot path gets metrics and no span."; design.md > What enforces each rule — "\| The pages state the agreed rules \| Review alone, because no test reads the prose of a page \|" | The pages hold every rule that the sentence names, at stored-data.md:10-35, diagrams.md:23, workspace.md:70, build.md:88-102 and telemetry.md:52-56. Neither scenario has a test, and the project context forbids a test that reads the prose of a page, so only a decision on the spec can raise the grade. | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The hook file wires the tasks | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 5 |
| The hook file wires the new checks | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 5 |
| A scan or a docs check in the wrong place fails | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks (the cases the scan as a top-level step, the scan of the working tree, the docs check before each commit) | covered | pass | 5 |
| The explicit hook keeps the top-level steps | verification-runs.txt: hk run pre-commit --all --plan --json \| jq -e | covered | pass | 5 |
| The build task builds and places the binary | crates/mu-cli/tests/build_task.rs: build_task_builds_signs_and_places_mu, build_task_places_the_mu_that_cargo_built | covered | pass | 3 |
| A failed step keeps the older file | crates/mu-cli/tests/build_task.rs: build_task_keeps_the_older_mu_after_a_failure | covered | pass | 3 |
| CI runs the build task | crates/mu-cli/tests/repo_config.rs: ci_runs_the_build_task | covered | pass | 3 |
| An unchanged build stays in place | crates/mu-cli/tests/build_task.rs: build_task_leaves_an_unchanged_build | covered | pass | 3 |
| A change places a new build | crates/mu-cli/tests/build_task.rs: build_task_places_a_changed_build | covered | pass | 3 |
| A checksum that fails stops the task | crates/mu-cli/tests/build_task.rs: build_task_stops_on_a_failed_checksum | covered | pass | 3 |
| A failed write of the stamp | crates/mu-cli/tests/build_task.rs: build_task_warns_on_a_failed_stamp | covered | pass | 3 |
| The task validates the specs | crates/mu-cli/tests/repo_config.rs: specs_task_validates_the_specs | covered | pass | 3 |
| The specs of the repository pass | hk.pkl: step specs, run by `mise run hooks:check` (hk check --all), exit 0 in verification-runs.txt | covered | not-run | 3 |
| The task runs the audit tests | crates/mu-cli/tests/repo_config.rs: audit_task_runs_the_tests | covered | pass | 3 |
| The scanner is pinned | crates/mu-cli/tests/repo_config.rs: gitleaks_is_pinned | covered | pass | 3 |
| The task builds and starts the client | crates/mu-cli/tests/client_task.rs: client_task_depends_on_build | covered | pass | 3 |
| A server of an older build | crates/mu-cli/tests/client_task.rs: client_task_warns_about_an_older_server | covered | pass | 3 |
| A server of the same build, or no server | crates/mu-cli/tests/client_task.rs: client_task_is_quiet_otherwise | covered | pass | 3 |
| The arguments reach the client | crates/mu-cli/tests/client_task.rs: client_task_passes_the_arguments | covered | pass | 3 |
| The design rules name the pages |  | missing | not-run | 5 |
| The pages exist |  | missing | not-run | 5 |
| The context names the direction and the safety page |  | missing | not-run | 5 |
| The apply guidance names the note and the plan |  | missing | not-run | 5 |
| A reader finds the migration rule |  | missing | not-run | 5 |
| A reader finds the other rules |  | missing | not-run | 5 |

### Not run

- The specs of the repository pass: no verification run names step specs
- The design rules name the pages: No test reads rules.design for these texts. design.md assigns the scenario to review alone. Review finds the texts at openspec/config.yaml:70-73.
- The pages exist: No test lists the pages. Review finds all five files under docs/src/content/docs/.
- The context names the direction and the safety page: No test reads the context. design.md assigns it to review alone. Review finds the texts at openspec/config.yaml:11-20.
- The apply guidance names the note and the plan: No test reads operations.apply.guidance. Review finds the texts at openspec/config.yaml:83-84.
- A reader finds the migration rule: The project context forbids a test that reads the prose of a page. Review finds the rule at stored-data.md:22-35.
- A reader finds the other rules: The project context forbids a test that reads the prose of a page. Review finds the rules at diagrams.md:23, workspace.md:70, build.md:88-102 and telemetry.md:52-56.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked`
- exit 0: `cargo nextest run -p mu-cli --test client_task --test build_task --locked`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_builds_signs_and_places_mu)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_the_mu_that_cargo_built)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_keeps_the_older_mu_after_a_failure)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_leaves_an_unchanged_build)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_a_changed_build)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_stops_on_a_failed_checksum)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_warns_on_a_failed_stamp)'`
- exit 0: `cargo nextest run -p mu-cli --test client_task --locked -E 'test(=client_task_depends_on_build)'`
- exit 0: `cargo nextest run -p mu-cli --test client_task --locked -E 'test(=client_task_is_quiet_otherwise)'`
- exit 0: `cargo nextest run -p mu-cli --test client_task --locked -E 'test(=client_task_passes_the_arguments)'`
- exit 0: `cargo nextest run -p mu-cli --test client_task --locked -E 'test(=client_task_warns_about_an_older_server)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=audit_task_runs_the_tests)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_runs_the_build_task)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=gitleaks_is_pinned)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=hooks_call_the_tasks)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=specs_task_validates_the_specs)'`
- exit 0: `hk run pre-commit --all --plan`
- exit 0: `mise run hooks:check`
- exit 0: `hk check --all --step specs`
- exit 0: `hk run pre-commit --all --plan --json | jq -e 'fmt, specs, audit and secrets are included'`
- exit 0: `mise run lint:specs`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E test(=build_task_builds_signs_and_places_mu)`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E test(=build_task_places_the_mu_that_cargo_built)`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E test(=build_task_keeps_the_older_mu_after_a_failure)`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E test(=build_task_leaves_an_unchanged_build)`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E test(=build_task_places_a_changed_build)`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E test(=build_task_stops_on_a_failed_checksum)`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E test(=build_task_warns_on_a_failed_stamp)`
- exit 0: `cargo nextest run -p mu-cli --test client_task --locked -E test(=client_task_depends_on_build)`
- exit 0: `cargo nextest run -p mu-cli --test client_task --locked -E test(=client_task_is_quiet_otherwise)`
- exit 0: `cargo nextest run -p mu-cli --test client_task --locked -E test(=client_task_passes_the_arguments)`
- exit 0: `cargo nextest run -p mu-cli --test client_task --locked -E test(=client_task_warns_about_an_older_server)`
- exit 0: `cargo nextest run -p mu-cli --test client_task --locked -E test(=client_task_reports_a_failed_status)`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E test(=audit_task_runs_the_tests)`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E test(=ci_runs_the_build_task)`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E test(=gitleaks_is_pinned)`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E test(=hooks_call_the_tasks)`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E test(=specs_task_validates_the_specs)`
- exit 0: `mise run check`

## Dropped

None.

## Lens notes

- verify: R-21 is gone: verification-runs.txt now records `mise run lint:specs` and `hk check --all --step specs`, both with exit 0, so the scenario 'The specs of the repository pass' has a run. No finding.
- verify: R-22 is gone: verification-runs.txt line 3 records `hk run pre-commit --all --plan --json \| jq -e ...` with exit 0, the run that the row asked for. No finding.
- verify: The record of that run gives the jq filter as a description ('fmt, specs, audit and secrets are included'), not its literal text. As written it would not compile and jq would exit 3, so the controller ran another filter. A record that keeps the literal filter would let a reader check what it asserted.
- verify: The three requirements on openspec/config.yaml and the pages stay PARTIAL only for the lack of a test. At head the code holds each SHALL sentence and each scenario. design.md assigns them to review alone, and the project context forbids a test of page prose. Their prior rows R-23, R-24 and R-25 are accepted, so the grade can only change by a decision on the spec or on the grading rule, not by a code fix.
- verify: Task 4.1 is open, but its only step is this review, so it is no open-task finding.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: Hooks call the tasks"],"The steps before a commit SHALL call the `fmt` task, the `lint:actions` task, the `lint:changes` task, the `lint:specs` task and the `test:audit` task."] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | D3 makes pre-commit an explicit hook, and by D3's own reading hk then keeps the top-level steps for the other hook names only. So fmt, lint:actions, lint:changes, lint:specs and test:audit stop running before a commit, but D2 claims they still run. No decision puts the top-level steps into the explicit pre-commit hook. The scenario 'The hook file wires the new checks' still passes with them gone. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"about the direction. One server serves several surfaces. A native Mac app and a shared client"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | No requirement states the context about the direction that the goal asks openspec/config.yaml to get. The one config requirement covers the design rules and the apply guidance only. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"configuration files and secrets. No password goes into a file. The repository is public, so"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? should-fix 0.61 | No requirement states the context about safety that the goal asks openspec/config.yaml to get: only the server writes configuration files and secrets, no password goes into a file, and examples and fixtures use made-up names. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"In contributing/workspace.md, under Seams: a seam gets a trait only if two or more"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | No requirement carries the seam rule of contributing/workspace.md (a trait only when two or more implementations ship), or the change that D1 makes to the existing seam rule of openspec/config.yaml. |
| R-5 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"client. Document the task."] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? should-fix 0.76 | The goal asks for the client task to be documented. Only task 3.1 does this, and no requirement or decision says what the documentation states. |
| R-6 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"Later decision of the owner (issue 256): `mu doctor` finds the migration state of stored data"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | No requirement states the content of stored-data.md. The goal and the proposal ask for the planned migration run through mu doctor, with a verb of its own and no names, and for the migration rule items. The only scenario checks that the file exists. |
| R-7 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The diagram page states that a change that builds a planned part of the target architecture"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? should-fix 0.64 | No requirement carries the rule that the proposal adds to the diagram page. The scenario 'The pages exist' already holds at head, because diagrams.md exists and holds only the older rule about altered architecture. |
| R-8 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"sub-issue of the phase plan."] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? should-fix 0.85 | The goal asks the apply guidance to say that the issue of a change is a sub-issue of the phase plan, and the proposal repeats this. The requirement names only changie new and kind:change, and D1 says nothing about the apply guidance. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The client task warns about an older server"],"for the line `build: different`, prints that the server runs"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | D6 matches the line 'build: different' with one space. At head, mu server status prints 'build:' and then three spaces, so a literal match of the D6 text never warns. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: One task builds mu for use"],"IF the binary that cargo built and the signing identity are the same as at the last placement"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | The stamp of D5 compares 'the identity', but no planned test changes the identity that security resolves while MU_SIGN_IDENTITY stays unset. A stamp of the raw variable keeps an unsigned build after a certificate is added, and reports it as up to date. |
| R-11 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: One task builds mu for use"],"IF a step of the task fails, THEN the task SHALL fail and SHALL keep the older file at that path."] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | D5 writes the stamp after the rename to target/local/mu. If that write fails, the set -eu script fails with the new file already in place, against the requirement that a failed step keeps the older file. No task handles or tests that step. |
| R-12 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The build task skips an unchanged build"],"If all are the same, it says on stderr that `target/local/mu` is up to date and exits with status 0."] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? blocker 0.60 | D5 names no guard against an empty checksum. In a probe under the test PATH /usr/bin:/bin, sha256sum (at /sbin on this Mac) was missing. sum="$(sha256sum built \| cut ...)" gave an empty value under set -eu, and the second run said 'up to date' after the built file changed. |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A change places a new build"],"or `target/local/mu` was changed or deleted"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | The scenario has four WHEN branches: another build, another identity, a changed target/local/mu and a deleted one. Task 2.1 names one test, build_task_places_a_changed_build, and lists none of them. The deleted-file branch takes the checksum of a missing file under set -eu. |
| R-14 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D6: The client task warns about an older server"],"Its run list has two commands, and mise passes the arguments of the"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | D6 gives the client task a run list of two commands. The helper task_script that the design reuses refuses a run list. So the planned test cannot run the whole task as mise does, and cannot prove that no command of the list sends server restart or server stop (I2). |
| R-15 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The secret scan is in an explicit `pre-commit` hook"],"A top-level step would also run in `hk check --all`, where nothing is staged, so it would pass with no scan."] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | D3 depends on gitleaks being in the explicit pre-commit hook with scan staged. As a top-level step it passes in hk check --all with no scan. Task 1.2 extends hook_gaps but plans no negative case for gitleaks as a top-level step, or without scan staged. |
| R-16 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: The pages exist"],"the files `stored-data.md` and `diagrams.md` exist"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | Task 3.2 covers the scenario 'The pages exist' with the test openspec_rules_point_to_pages, which by its name reads only openspec/config.yaml. No step asserts that stored-data.md and diagrams.md exist. |
| R-17 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`Workspace` and its stand-ins in `crates/mu-cli/tests/build_task.rs`, and `task_script` and"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | The Reuse row says the tests of the client task reuse Workspace, but Workspace is private to build_task.rs, a separate test crate. client_task.rs can only copy it, and no task moves it. |
| R-18 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-cli/src/server_control.rs",287] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  |  | mu server status also prints 'build:   unknown' when a binary mark cannot be read. D6 warns only for different. No scenario and no Not covered item says what the client task does for unknown. |
| R-19 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Requirement: One task starts the client"],"starts `target/local/mu client` with the arguments of the task"] | resolved | resolved in round 3 from fixed 1b50eaf8a8d2cddadbba531b2af8490904303622 | 1 |  | severity? should-fix 0.83 | The requirement passes the arguments of the task to the client, but no scenario tests an argument. The static scenario reads only the text of the last command, so an argument with a space or a leading dash is not covered. |
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Review and checks"],"4.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none"] | resolved | resolved in round 4 from fixed b63a8799b0421ea9a2e26b90bbb69b223fb4089b | 3 |  |  | Task 4.2 is not done in tasks.md. It is not the review or the archive, so it does not stay open while the review runs. |
| R-21 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The specs of the repository pass"] |  | regressed from fixed 4bf509c2814c977c387451ba048fab4496be66d9 | 4 |  |  | covered row 'The specs of the repository pass' has no verification run |
| R-22 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Hooks call the tasks"] | resolved | resolved in round 5 from fixed 4bf509c2814c977c387451ba048fab4496be66d9 | 4 |  |  | the requirement 'Hooks call the tasks' is PARTIAL: The hook file holds every step the sentence names, and hooks_call_the_tasks proves the first three scenarios. The scenario 'The explicit hook keeps the top-level steps' has no test and no recorded run: verification-runs.txt holds no `hk run pre-commit --all --plan`, and a ticked task 1.1 is no evidence. A recorded run of that command whose plan shows fmt, specs and audit beside secrets would cover it. |
| R-23 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The OpenSpec rules point to the pages that own them"] | accepted | ticket: none; reason: The operator chose review alone for the configuration rules and the pages, because a test of their words checks wording, not behavior, and the project context forbids tests of page prose. |  | operator override |  | the requirement 'The OpenSpec rules point to the pages that own them' is PARTIAL: The code holds: rules.design holds the stored-data, diagrams and telemetry rules and the seam rule asks for two shipped implementations, and the five pages exist. Neither scenario has a test. repo_config.rs already reads rules.design in design_rules_name_spikes_page, so a test of the same kind could cover both scenarios. |
| R-24 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The OpenSpec context and apply guidance point to the pages"] | accepted | ticket: none; reason: The operator chose review alone for the configuration rules and the pages, because a test of their words checks wording, not behavior, and the project context forbids tests of page prose. |  | operator override |  | the requirement 'The OpenSpec context and apply guidance point to the pages' is PARTIAL: The code holds: the context names surfaces, the client core, architecture/target, made-up names and contributing/stored-data, and the apply guidance names changie new, kind:change, sub-issue and contributing/openspec. Neither scenario has a test; the design assigns both to review alone. |
| R-25 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The pages state the agreed rules"] | accepted | ticket: none; reason: The operator chose review alone for the configuration rules and the pages, because a test of their words checks wording, not behavior, and the project context forbids tests of page prose. |  | operator override |  | the requirement 'The pages state the agreed rules' is PARTIAL: The pages hold every rule the sentence names: stored-data.md, diagrams.md:23, workspace.md:70, build.md:88-102 and telemetry.md:52-56. Neither scenario has a test, and the project context forbids a test that reads the prose of a page. So the fix is a decision on the spec, not code. The operator decides whether a scenario that the design assigns to review alone can be MET. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .gitleaks.toml | 94eea28a9b3292b17c7b9a243f688f5db1e3e84b | sha256:60155816cbaa0f302893d17eb9f7989328467e5cd0469f5b08e9a5e414970810 |
| CONTRIBUTING.md | e353e92cbdc2042f977af1cffbaa729eb548a76d | sha256:955743869f7d4d16d0573cffad11db305ce9fca5789ca467ee2a4382a9245c2d |
| crates/mu-cli/tests/build_task.rs | a794a3196412b5b7880bc324af13cdc3a2cd6cad | sha256:b147711dfb4272a95e7a38276c381410d219d0b11701c372cc0e61f4e05c93b3 |
| crates/mu-cli/tests/client_task.rs | b49254846709ab12314956799ddc4a44da330016 | sha256:bc8d2af15e29ed3d59ab572b72970a3740936725a231155d3ce2075bd946f9e7 |
| crates/mu-cli/tests/repo_config.rs | 33255916ea99b575eab9bafb68f595e07d411630 | sha256:d56f945e35651d9fd5d9fefb755d530cfacd294b6d661cc94a5b8b1979b03996 |
| crates/mu-cli/tests/support/mod.rs | 55e9798e9047ed0aa9c8592392978a12276e5523 | sha256:2cc8010034a4768df7b805ab3c2c517125e6476b783cf537abc26a34d0fd41e7 |
| docs/src/content/docs/contributing/build.md | 7ed304548704c52754cb6f124e3618799ada976b | sha256:284c14a91d915a1e895be518248b65f924f56bc5155f1171a775beb5bc6fb5b6 |
| docs/src/content/docs/contributing/diagrams.md | fa7c63eb1886a20aa0f0f91620a08b1647762c5a | sha256:9f26e80c115c39f3599fe23c41dcdbf977aa8734ebd6f13f50e4fb671feb5ce8 |
| docs/src/content/docs/contributing/stored-data.md | 61302e6cfac6b5cdcf7e4161a20a042daf283c45 | sha256:691287648dcde4e419920278b892a80fa921dbd2269990319a7816389d13cd5a |
| docs/src/content/docs/contributing/workspace.md | f3c3c3fa12200cb5f81b3771812663b33a2832df | sha256:566b66bfacaff98f9438a66001fc1bc1d3307086bec3419bda233a02bd8e57ad |
| docs/src/content/docs/decisions/telemetry.md | c6aff731a9b2386a1b06c972d3dc73ae82e7b460 | sha256:a54ade019acd5f3ac7e794d625c2aec58006b772a0638a0b6027e426067e0c0c |
| hk.pkl | 6f56dc3f13860486b7fdc679c330540ae42718e3 | sha256:ca177c026936528e8f3d4375ff8ba599a3605445e79f09064e56eb8924077d1d |
| mise.toml | 9f24c465f11d74db6cfc4634a40a85a75d02fbd0 | sha256:e55098094b98d41b7f5c70fe935c4056c4d96ba11e58961eb66d9feb02bcc2fe |
| openspec/changes/workflow-config/.openspec.yaml | c9678acbdac07a9dbe0184f73ab651572a7e4b4a |  |
| openspec/changes/workflow-config/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/workflow-config/design.md | 50b144dd4eb459215707902c76d2d42dfbcf991d |  |
| openspec/changes/workflow-config/proposal.md | 33ff9759c094e9576b364273d2558ab651bfe96b |  |
| openspec/changes/workflow-config/specs/developer-workflow/spec.md | 7aad59a09ee40f62d01ccc23409a512709bb7455 |  |
| openspec/changes/workflow-config/tasks.md | sha256:b00bbb16dc1dc65d8670dfd70a600fa564e5c4c2e9d0376cc342863e45676997 |  |
| openspec/config.yaml | 40d3bb62f0c05d451e407e28024b522a24d42295 | sha256:a9ad9e9f01c8d320f40d1213f2902e80fe8b7988348961aaa64db601692e3a11 |
| openspec/review.json | absent |  |

## Plan review (2026-12-15)

Verdict approve at head 2a8b8ad8d2004b5c83afc020e4beed40d1879faf.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
