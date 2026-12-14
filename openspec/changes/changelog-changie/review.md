---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-14T03:58:38+00:00
head: cff4d9fe5d322d13c446c2996cba23eeac2438fb
round: 4
next_id: 24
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
| R-19 | verify | blocker | in-change | The loop of lint:changes lists `*` and `.[!.]*`, so it never sees a hidden file whose name starts with two dots. A file `.changes/unreleased/..note.yml` passes the task, and so does a `..a.yaml` with no body, because Changie accepts an empty body. | mise.toml:81 — "for note in .changes/unreleased/* .changes/unreleased/.[!.]*; do" | Add the pattern `.changes/unreleased/..?*` to the list of the loop, and add a case `..note.yml` to the_notes_check_refuses_a_bad_tree. |  | severity? should-fix 0.80 | unmet-requirement |
| R-20 | verify | blocker | in-change | The exception asks that the reason start with a letter or a digit. A body line such as 'Changelog: none, `build.rs` only' or 'Changelog: none: "typo"' has a reason after a comma or a colon, and the task refuses it. | mise.toml:122 — "\| grep -Ei '^[[:space:]>*-]*Changelog:[[:space:]]*none[[:space:]]*([,;:.(-]\|—\|–)[[:space:]]*[[:alnum:]]'; then" | End the pattern with `[^[:space:]<]` in place of `[[:alnum:]]`, so the placeholder and an empty reason still fail, and add a body case whose reason starts with a backtick. |  | severity? should-fix 0.72 | unmet-requirement |
| R-22 | verify | blocker | in-change | the requirement 'Change notes are checked' is PARTIAL: The sentence 'It SHALL also fail for another file in `.changes/unreleased/` than `.gitkeep` or `*.yaml`, also a hidden one' breaks on `..note.yml`: the task passes (ver-1). The test of 'A note that Changie does not read' does not assert that the message names the file (ver-2). | review > requirement — "Change notes are checked" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-23 | verify | blocker | in-change | the requirement 'A change that a user can see has a note' is PARTIAL: The scenario 'A stated exception' says a line `Changelog: none` with a reason after a comma or a colon succeeds, but 'Changelog: none, `build.rs` only' fails, because the reason must start with [[:alnum:]] (ver-3). No body case uses a colon after none, so that part of the scenario has no test that fails without it. | review > requirement — "A change that a user can see has a note" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-21 | verify | should-fix | in-change | The scenario 'A note that Changie does not read' says the task fails and names the file. The test asserts only the text of the reason, so it still passes if the message drops the file name. | crates/mu-cli/tests/changelog.rs:183 — "("note.yml", "kind: Added\\nbody: A change.\\n", name)," | For the two `.yml` cases, also assert that stderr holds the path of the file, such as `.changes/unreleased/note.yml`. |  |  | false-test |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-18 | verify | blocker | the requirement 'The documentation states the rules of the notes' is PARTIAL: The text holds on review, but the scenario 'A contributor finds the rules' has no test, because the project rule 'No test reads the prose of a documentation page' leaves it to review. R-18 records this, and the operator accepted it. | review > requirement — "The documentation states the rules of the notes" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-18 | blocker | accepted | Owner rule: no test checks the prose of a docs page (openspec/config.yaml context). Review alone covers the scenario 'A contributor finds the rules', and the verify agent read the pages and found the rules there. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 218675d9a8fb9c74bfe926be973a96c6343aa35c | 35f8e50329b40713fc15f2544ff574d8f751442849a7586a46c5a7ac2be24209 | 1d5e547f36ef | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | d94d9a3106623efc1adde92842c82a2e8f0f2fc9 | 04ea45aee10b5f477871346036ade8483150600b7b5e44f2cce3f47d17d326d1 | d10137ce742e | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 149233f45d25c80f31bc1fa4c62924d821119892 | 4fd9719888dc3fe6e13674ff53c604a5883da4ef0f34ac00c94a98feb35cba0d | d10137ce742e | changes-requested | 1 | 0 | 0 | 17 |  |
| 4 | implementation | pass | cff4d9fe5d322d13c446c2996cba23eeac2438fb | 8f631177f655df83ca966b6867162146bbf766a9714c7101e9ffd66428e128a0 | 8c47d669b489 | changes-requested | 5 | 1 | 0 | 0 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Change notes are checked | PARTIAL | mise.toml:81 — "for note in .changes/unreleased/* .changes/unreleased/.[!.]*; do"; mise.toml:95 — "if ! yq -e '(.body // "") \| test("[^[:space:]]")' "$note" > /dev/null; then"; mise.toml:101 — "changie merge --dry-run \| diff - CHANGELOG.md"; mise.toml:13 — "changie = "1.27.0""; crates/mu-cli/tests/changelog.rs:190 — "assert!(message.contains(reason), "{file}: {text:?}: {message}");" | The sentence 'It SHALL also fail for another file in `.changes/unreleased/` than `.gitkeep` or `*.yaml`, also a hidden one' breaks on `..note.yml`: the task passes (ver-1). The test of 'A note that Changie does not read' does not assert that the message names the file (ver-2). | 4 |
| A change that a user can see has a note | PARTIAL | mise.toml:118 — "if title_is '^[a-z]+\\((deps\|ci\|docs\|openspec\|skills\|spikes\|test\|tests)\\)!*:'; then exit 0; fi"; mise.toml:127 — "notes="$(git diff --name-only --no-renames --diff-filter=AM "${CHANGE_NOTE_BASE:-origin/main}...HEAD" -- '.changes/unrel"; .github/workflows/ci.yml:64 — "- run: mise run lint:change-note"; crates/mu-cli/tests/changelog.rs:335 — "for (body, passes) in [" | The scenario 'A stated exception' says a line `Changelog: none` with a reason after a comma or a colon succeeds, but 'Changelog: none, `build.rs` only' fails, because the reason must start with [[:alnum:]] (ver-3). No body case uses a colon after none, so that part of the scenario has no test that fails without it. | 4 |
| The notes follow the version policy | MET | .changie.yaml:15 — "auto: minor"; CHANGELOG.md:9 — "## v0.1.0 - 2026-12-13"; Cargo.toml:7 — "version = "0.2.0""; crates/mu-cli/tests/changelog.rs:135 — "assert_eq!(version(&next), [major, minor + 1, 0]);"; crates/mu-cli/tests/changelog.rs:150 — "assert!(versions.contains(&[0, 1, 0]), "{versions:?}");"; crates/mu-cli/tests/changelog.rs:152 — "assert!(version(&workspace_version(&repo_file("Cargo.toml"))) >= newest);" |  | 4 |
| The documentation states the rules of the notes | PARTIAL | docs/src/content/docs/contributing/changelog.md:48 — "If the type is `feat`, `fix` or `perf`, or a `!` is before the colon, the pull request needs a note."; AGENTS.md:16 — "A pull request with a change that a user can see adds a change note with `changie new`."; .github/pull_request_template.md:10 — "A change that a user can see has a note from "changie new"." | The text holds on review, but the scenario 'A contributor finds the rules' has no test, because the project rule 'No test reads the prose of a documentation page' leaves it to review. R-18 records this, and the operator accepted it. | 4 |
| A merge writes the workspace version | MET | .changie.yaml:35 — "find: '(\\[workspace\\.package\\]\\nversion = )"[^"]*"'"; .changie.yaml:36 — "replace: '${1}"{{.VersionNoPrefix}}"'"; crates/mu-cli/tests/changelog.rs:115 — "assert_eq!(workspace_version(&after), "9.9.9");"; crates/mu-cli/tests/changelog.rs:121 — "assert_eq!(changed.len(), 1, "{changed:?}");" |  | 4 |
| Hooks call the tasks | MET | hk.pkl:17 — "check = "mise run lint:changes""; crates/mu-cli/tests/repo_config.rs:473 — "if !steps.contains("check = \\"mise run lint:changes\\"") {"; crates/mu-cli/tests/repo_config.rs:1003 — "assert_eq!(hook_gaps(&repo_file("hk.pkl")), none);" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A good tree passes | crates/mu-cli/tests/changelog.rs: the_notes_check_takes_a_good_tree | covered | pass | 4 |
| A note with no body | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 4 |
| A file with two notes | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 4 |
| A note with a kind that the configuration does not have | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 4 |
| A note that Changie does not read | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | partial | pass | 4 |
| A changelog edited by hand | crates/mu-cli/tests/changelog.rs: the_notes_check_refuses_a_bad_tree | covered | pass | 4 |
| A feature with no note | crates/mu-cli/tests/changelog.rs: a_change_that_a_user_sees_needs_a_note | covered | pass | 4 |
| A feature with a note | crates/mu-cli/tests/changelog.rs: a_change_that_a_user_sees_needs_a_note | covered | pass | 4 |
| Work that needs no note | crates/mu-cli/tests/changelog.rs: a_change_that_a_user_sees_needs_a_note | covered | pass | 4 |
| A scope outside the program | crates/mu-cli/tests/changelog.rs: a_change_that_a_user_sees_needs_a_note | covered | pass | 4 |
| A mark in the text of a title | crates/mu-cli/tests/changelog.rs: a_change_that_a_user_sees_needs_a_note | covered | pass | 4 |
| A deleted note | crates/mu-cli/tests/changelog.rs: a_change_that_a_user_sees_needs_a_note | covered | pass | 4 |
| A note of the base branch | crates/mu-cli/tests/changelog.rs: a_change_that_a_user_sees_needs_a_note | covered | pass | 4 |
| A stated exception | crates/mu-cli/tests/changelog.rs: a_change_that_a_user_sees_needs_a_note | partial | pass | 4 |
| An exception with no reason | crates/mu-cli/tests/changelog.rs: a_change_that_a_user_sees_needs_a_note | covered | pass | 4 |
| CI runs the requirement | crates/mu-cli/tests/repo_config.rs: ci_requires_a_change_note | covered | pass | 4 |
| No kind raises the major number | crates/mu-cli/tests/changelog.rs: no_kind_raises_the_major_number | covered | pass | 4 |
| The first entry | crates/mu-cli/tests/changelog.rs: the_changelog_holds_the_first_version | covered | pass | 4 |
| A contributor finds the rules | none: review only, by the project rule on documentation prose | missing | not-run | 4 |
| A merge of a new version | crates/mu-cli/tests/changelog.rs: a_merge_writes_the_workspace_version | covered | pass | 4 |
| The hook file wires the tasks | crates/mu-cli/tests/repo_config.rs: hooks_call_the_tasks | covered | pass | 4 |

### Not run

- A contributor finds the rules: No test reads the prose of a documentation page. The page holds the notes, the checks, the versions and the release steps on review.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test changelog --locked`
- exit 0: `cargo nextest run -p mu-cli --test changelog --test repo_config --locked && mise run hooks:check`
- exit 0: `cargo nextest run -p mu-cli --test changelog --test repo_config --locked && mise run lint:actions`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test changelog --locked -E 'test(=a_change_that_a_user_sees_needs_a_note)'`
- exit 0: `cargo nextest run -p mu-cli --test changelog --locked -E 'test(=a_merge_writes_the_workspace_version)'`
- exit 0: `cargo nextest run -p mu-cli --test changelog --locked -E 'test(=no_kind_raises_the_major_number)'`
- exit 0: `cargo nextest run -p mu-cli --test changelog --locked -E 'test(=the_changelog_holds_the_first_version)'`
- exit 0: `cargo nextest run -p mu-cli --test changelog --locked -E 'test(=the_notes_check_refuses_a_bad_tree)'`
- exit 0: `cargo nextest run -p mu-cli --test changelog --locked -E 'test(=the_notes_check_takes_a_good_tree)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_requires_a_change_note)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=hooks_call_the_tasks)'`

## Dropped

None.

## Lens notes

- verify: No new or changed test relies on a wait: each test runs its script, git and changie to completion with Command::output or Command::status.
- verify: R-18 is accepted: the documentation requirement stays PARTIAL because its scenario is review only. On review, contributing/changelog.md, AGENTS.md and the pull request template state the rules that the requirement names.
- verify: The pull request template line is a comment, and the test of the template body asserts that the task refuses it, which matches the Not covered entry on comments only in that a comment line does not start with the words.
- verify: unlisted-edge: a reason after the separator that starts with a non-ASCII letter fails under the C locale of the test, because [[:alnum:]] matches ASCII only. The fix of ver-3 removes it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"the 0.1.0 entry"] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.77 | The goal and What Changes ask for a 0.1.0 entry, but no requirement of the delta spec states it. Only D1 and task 1.1 make it, so nothing holds the built CHANGELOG.md to it. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"version 0.2.0"] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.79 | The goal asks for the version 0.2.0, but no requirement states the workspace version. 'A merge writes the workspace version' says only what a merge writes, and a merge of v0.1.0 writes 0.1.0. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"documentation: the Contributing pages under docs/, AGENTS.md, and any page"] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | The goal and What Changes ask for documentation of the notes, the versions and the release steps. No requirement states it, and task 4.1 says it covers none. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The kinds are those of Keep a Changelog. Before 1.0.0, `changie batch auto` raises the minor number for `Added`, `Changed`, `Deprecated` and `Removed`, and the patch number for `Fixed` and `Security`."] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.74 | The version policy of What Changes has no requirement: the auto levels of the kinds before 1.0.0 and the minor or patch number of a release. D1 and D6 state it, but no requirement does. |
| R-5 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: CI runs the requirement"],"the checkout of that job has the full history"] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.64 | The scenario asks for a full-history checkout and a base commit in CHANGE_NOTE_BASE. D4, D5 and task 3.1 add only a step: D5 says the commits job already has what it needs, but its checkout is shallow. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D1: The layout of `changie init`, with the versions of the tags"],"The `auto` levels stay below 1.0.0: no kind raises the major number."] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | D1 keeps every auto level below major, but changie init sets Changed and Removed to auto: major, and no task changes them or tests it. A probe with Changie 1.27.0 batched a Changed note after v0.1.0 as v1.0.0. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: Change notes are checked"],"IF a note cannot be read or has no body, THEN the task SHALL fail."] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | The body check of lint:changes has no planned inputs past missing and empty. A probe showed that yq prints the text `null` for a missing body and keeps a body of spaces, and Changie accepts both. A note with `body: "  "` or `body: null` can pass a check written as an emptiness test. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Scenario: A good tree passes"],"the script of `lint:changes` runs on the files of the repository, with a well formed note added"] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | No test runs lint:changes on an unreleased directory that holds only `.gitkeep`. That is the tree after task 1.1 and after every release. A shell loop over `.changes/unreleased/*` gets the bare pattern there and can refuse a good tree. The good-tree scenario always adds a note. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Scenario: An exception with no reason"],"the body holds a line `Changelog: none` and no reason, or the words are only inside a longer line"] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | No planned case has a body with CRLF line ends, which GitHub keeps for a body written in the web form. Then the line `Changelog: none` ends in a carriage return, and a check for 'text after none' counts it as a reason. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: A change that a user can see has a note"],"IF the title has the type `feat`, `fix` or `perf`, or a `!`, and the branch adds no note"] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | ped-5: The requirement asks for a note on 'a `!`' anywhere in the title, but conventional commits mark a breaking change only before the colon. No scenario passes a title with `!` in its description, such as `docs: warn louder!`. A script that matches `*!*` then asks for a note.; ped-6: The requirement fails a `fix` or `!` title with no note, and the scope scenario passes `fix(deps): x`. No artifact says which rule wins for `fix(deps)!: x` or `feat(ci)!: x`, and no test passes that edge. The requirement sentence also leaves out the scope exemption that its scenario holds. |
| R-11 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path",".github/pull_request_template.md",7] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | Task 3.1 adds the exception line to the pull request template, whose other lines are list items such as `- Closes #`. The check refuses the words inside a longer line. No case decides whether `- Changelog: none, reason` passes, so the template can give a form that the check refuses. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"run a script of a task as `crates/mu-cli/tests/build_task.rs` does"] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | The plan has changelog.rs run task scripts the way build_task.rs does, but that code is private to build_task.rs, so the new file gets a second copy of it. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Requirement: A change that a user can see has a note"],"CI SHALL run it for each pull request, with the title, the body and the base commit."] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.69 | In CI the checkout of a pull request is its merge commit. A diff from `CHANGE_NOTE_BASE` to that commit with two dots also counts notes that landed on main after the base commit, so a branch with no note can pass. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Scenario: A feature with a note"],"the branch adds or edits a file `.changes/unreleased/*.yaml`"] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.76 | A branch that deletes a note shows that file in a name-only diff. No scenario says whether a deleted note counts, and `## Not covered` does not list it. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I3: No title and no body of a pull request runs as shell code."] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | I3 holds over every title and body, an unbounded domain. A fixed list of payloads misses a quoting form. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Requirement: A merge writes the workspace version"],"a new version is batched and merged in a copy of the repository files"] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | The changelog tests need a temporary copy of repository files with one thing broken, and the plan does not name TreeCopy, the existing helper for that. |
| R-17 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: The requirement of a note is a task that reads the title"],"The body line `Changelog: none` follows the line `Closes: none` of this repository."] | resolved | resolved in round 3 from fixed d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.69 | D4 models `Changelog: none` on `Closes: none` but does not name the existing matcher of that line, which ignores case and allows list and quote markers. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The documentation states the rules of the notes"] | accepted | ticket: none; reason: Owner rule: no test checks the prose of a docs page (openspec/config.yaml context). Review alone covers the scenario 'A contributor finds the rules', and the verify agent read the pages and found the rules there. |  | operator override |  | the requirement 'The documentation states the rules of the notes' is PARTIAL: The text holds on review, but the scenario 'A contributor finds the rules' has no test that fails without its behavior. The project rule 'No test reads the prose of a documentation page' and task 4.1 leave it to review alone, so the operator decides whether the scenario stays review-only. |
| R-19 | 4 | 4 | blocker | in-change | unmet-requirement | ["path","mise.toml",81] | fixed | acaf3db66cc7da61e0019ac7bb48834945815661 | 4 |  | severity? should-fix 0.80 | The loop of lint:changes lists `*` and `.[!.]*`, so it never sees a hidden file whose name starts with two dots. A file `.changes/unreleased/..note.yml` passes the task, and so does a `..a.yaml` with no body, because Changie accepts an empty body. |
| R-20 | 4 | 4 | blocker | in-change | unmet-requirement | ["path","mise.toml",122] | fixed | acaf3db66cc7da61e0019ac7bb48834945815661 | 4 |  | severity? should-fix 0.72 | The exception asks that the reason start with a letter or a digit. A body line such as 'Changelog: none, `build.rs` only' or 'Changelog: none: "typo"' has a reason after a comma or a colon, and the task refuses it. |
| R-21 | 4 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/changelog.rs",183] | fixed | acaf3db66cc7da61e0019ac7bb48834945815661 | 4 |  |  | The scenario 'A note that Changie does not read' says the task fails and names the file. The test asserts only the text of the reason, so it still passes if the message drops the file name. |
| R-22 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Change notes are checked"] | fixed | acaf3db66cc7da61e0019ac7bb48834945815661 | 4 |  |  | the requirement 'Change notes are checked' is PARTIAL: The sentence 'It SHALL also fail for another file in `.changes/unreleased/` than `.gitkeep` or `*.yaml`, also a hidden one' breaks on `..note.yml`: the task passes (ver-1). The test of 'A note that Changie does not read' does not assert that the message names the file (ver-2). |
| R-23 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A change that a user can see has a note"] | fixed | acaf3db66cc7da61e0019ac7bb48834945815661 | 4 |  |  | the requirement 'A change that a user can see has a note' is PARTIAL: The scenario 'A stated exception' says a line `Changelog: none` with a reason after a comma or a colon succeeds, but 'Changelog: none, `build.rs` only' fails, because the reason must start with [[:alnum:]] (ver-3). No body case uses a colon after none, so that part of the scenario has no test that fails without it. |

## Reviewed files

| path | content |
|---|---|
| .changes/header.tpl.md | df8faa7b2d5a81c7f3e60af9025458e0ffb6e898 |
| .changes/unreleased/.gitkeep | e69de29bb2d1d6434b8b29ae775ad8c2e48c5391 |
| .changes/v0.1.0.md | d21c0e904314d0fbdacdd18413296afaa5f3b9d9 |
| .changie.yaml | a80559c809e08bef1b360dbb8f9752c42b0fef8b |
| .github/pull_request_template.md | d1c8edb8d224d42b72c4f2f82584737cb607185d |
| .github/workflows/ci.yml | 3f76d86f3d64404977739da06eed9de5656d6155 |
| AGENTS.md | 330450b44fb76aca1402cb8c799481a3e0c8c5f4 |
| CHANGELOG.md | dff7a63a86aa9c36e009fcc3ef41f4cffa563b17 |
| CONTRIBUTING.md | f6187815a135b3fff6a66b55626b0be1addde91a |
| Cargo.lock | 3192c015e6ee93a7dd7b28568b1546eca566b399 |
| Cargo.toml | 624a5061407ad5992b391087ae01482d8a43a65d |
| README.md | 3a22ae3ce11194c56fc740f49b7b7db4f54d10f4 |
| SECURITY.md | d0c93c16845096e07d6d0cba5efb7dbf49846db4 |
| crates/mu-cli/tests/build_task.rs | 04e9e02d8c87c90706eef459ed9ab81207c8e617 |
| crates/mu-cli/tests/changelog.rs | 4615e88ef3c0ef51d9050da4dead976137b28488 |
| crates/mu-cli/tests/repo_config.rs | 396345adf136807f3a64ce8520b326f40987c1d9 |
| crates/mu-cli/tests/support/mod.rs | 4d4664b1a0e7b0502ed99721631aa7cdf046589f |
| docs/src/content/docs/contributing/build.md | 961e291c49ccff5dc45872ac18e9c90e36aba2bd |
| docs/src/content/docs/contributing/changelog.md | 2ba44fab37b171e67be215dc52398ed7c3c1e54f |
| docs/src/content/docs/contributing/workspace.md | 281dfd7ba07086c77df046e51af0835651d6efd5 |
| docs/src/content/docs/index.md | 5c3742310425c8c295d91eab42a7e89397a5e921 |
| hk.pkl | ab46593293a7124b1bb08350acb218e5ebd3c93c |
| mise.toml | 1a72230b9d7270bc00854096456973f46f3970b2 |
| openspec/changes/changelog-changie/.openspec.yaml | e6af06e6eda52c6988942253039ec7a03e95f1c4 |
| openspec/changes/changelog-changie/clarify.md | 9cf0e837b6a7b40b5d861b41d45c727d91275ae4 |
| openspec/changes/changelog-changie/design.md | 81b87406186284c8655141be2cf4e3bf6702ec60 |
| openspec/changes/changelog-changie/proposal.md | 83e121746e4a90052a39897467dd393bdcd4e27a |
| openspec/changes/changelog-changie/specs/developer-workflow/spec.md | 6eb0cc675ba34ee6e827bc63464caf6251612fbc |
| openspec/changes/changelog-changie/tasks.md | sha256:b1c0cd3e722e4df340d8f84bc52bc1981f0291c44122e15c6312f7d91255fb38 |
| openspec/review.json | absent |

## Plan review (2026-12-14)

Verdict approve at head d94d9a3106623efc1adde92842c82a2e8f0f2fc9.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
