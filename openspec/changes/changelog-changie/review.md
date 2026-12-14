---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-14T03:31:08+00:00
head: 218675d9a8fb9c74bfe926be973a96c6343aa35c
round: 1
next_id: 18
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

- osr-plan-approach: Does a release run `changie batch auto` or `changie batch minor\|patch` by the phase rule of D6? The two give different numbers for a release between phases that holds an Added note, and the release steps of the new page depend on the answer.

## Intent

| item | source | requirements |
|---|---|---|
| Add a changelog with Changie and the Changie configuration | goal | Change notes are checked; A merge writes the workspace version |
| Add the 0.1.0 entry | goal | none |
| Set the version 0.2.0 | goal | none |
| Pin the Changie tool in mise.toml, where Renovate can see the pin | goal | Change notes are checked |
| Decide what belongs in a pre-commit hook, in a pre-push hook and in CI, such as a well formed note and a note for a change that a user can see | goal | Change notes are checked; A change that a user can see has a note; Hooks call the tasks |
| Say which work needs no note, such as dependency updates and OpenSpec archives, and do not block those | goal | A change that a user can see has a note |
| Update the documentation: the Contributing pages under docs/, AGENTS.md, and any page that states the version or the release steps | goal | none |
| Settle whether changie merge also writes the version in Cargo.toml | goal | A merge writes the workspace version |
| Changie keeps the change notes. A note is one file in `.changes/unreleased/`. `CHANGELOG.md` is built from the files of the released versions. | what-changes | Change notes are checked |
| A 0.1.0 entry records the first version for daily use, at the end of Phase 1. | what-changes | none |
| The workspace version becomes 0.2.0, the version of the next release. | what-changes | none |
| `changie merge` also writes the workspace version in `Cargo.toml`. | what-changes | A merge writes the workspace version |
| `mise.toml` pins Changie. | what-changes | Change notes are checked |
| A task `lint:changes` checks the notes and `CHANGELOG.md`. A step of `hk` runs it before a commit, and the `hooks` job of CI runs it on every file. | what-changes | Change notes are checked; Hooks call the tasks |
| A task `lint:change-note` requires a note from a pull request with a change that a user can see. The `commits` job of CI runs it. | what-changes | A change that a user can see has a note |
| The Contributing pages, `AGENTS.md` and the pull request template describe the notes, the versions and the release steps. | what-changes | none |
| If the title has the type `feat`, `fix` or `perf`, or has a `!`, the pull request needs a note. | what-changes | A change that a user can see has a note |
| No note is needed for the scopes `deps`, `ci`, `docs`, `openspec`, `skills`, `spikes`, `test` and `tests`. No note is needed for another type, so dependency updates and OpenSpec archives pass. | what-changes | A change that a user can see has a note |
| A line `Changelog: none` with a reason, in the body of the pull request, skips the requirement. There is no label for this. | what-changes | A change that a user can see has a note |
| The pre-push hook gets no new step, because the title of a pull request is not known at a push. | what-changes | Hooks call the tasks |
| A note with no body, a file in `.changes/unreleased/` that is not `*.yaml`, and a `CHANGELOG.md` edited by hand are refused. | what-changes | Change notes are checked |
| The kinds are those of Keep a Changelog. Before 1.0.0, `changie batch auto` raises the minor number for `Added`, `Changed`, `Deprecated` and `Removed`, and the patch number for `Fixed` and `Security`. | what-changes | none |
| A release is made at the end of a phase and raises the minor number. A release between two phases raises the patch number. | what-changes | none |
| `changie merge` between two releases sets the workspace version back to the newest released one. Only review catches this. | what-changes | A merge writes the workspace version |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The goal and What Changes ask for a 0.1.0 entry, but no requirement of the delta spec states it. Only D1 and task 1.1 make it, so nothing holds the built CHANGELOG.md to it. | .openspec.yaml > goal — "the 0.1.0 entry" | Add a requirement, or a scenario under 'Change notes are checked', that CHANGELOG.md and .changes/ hold a v0.1.0 version entry, decided by a test on the repository files. |  | severity? should-fix 0.77 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The goal asks for the version 0.2.0, but no requirement states the workspace version. 'A merge writes the workspace version' says only what a merge writes, and a merge of v0.1.0 writes 0.1.0. | .openspec.yaml > goal — "version 0.2.0" | Add a requirement that the version of [workspace.package] is the version of the next release (0.2.0 at this change), with a scenario on Cargo.toml and Cargo.lock. |  | severity? should-fix 0.79 | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | The goal and What Changes ask for documentation of the notes, the versions and the release steps. No requirement states it, and task 4.1 says it covers none. | .openspec.yaml > goal — "documentation: the Contributing pages under docs/, AGENTS.md, and any page" | Add a requirement that the Contributing pages, AGENTS.md and the pull request template state the note rules, the version policy and the release steps. State in design.md that review alone enforces it, and point task 4.1 at it. |  |  | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | The version policy of What Changes has no requirement: the auto levels of the kinds before 1.0.0 and the minor or patch number of a release. D1 and D6 state it, but no requirement does. | proposal.md > What Changes — "The kinds are those of Keep a Changelog. Before 1.0.0, `changie batch auto` raises the minor number for `Added`, `Change" | Add a requirement that the kinds of .changie.yaml are those of Keep a Changelog and that no kind has auto major, with a scenario on .changie.yaml. Cover the release numbering by the documentation requirement of pap-3. |  | severity? should-fix 0.74 | unmet-requirement |
| R-5 | plan-approach | blocker | in-change | The scenario asks for a full-history checkout and a base commit in CHANGE_NOTE_BASE. D4, D5 and task 3.1 add only a step: D5 says the commits job already has what it needs, but its checkout is shallow. | specs/developer-workflow/spec.md > Scenario: CI runs the requirement — "the checkout of that job has the full history" | In D5 and task 3.1, set fetch-depth: 0 on the checkout of the commits job and pass the base commit of the pull request in CHANGE_NOTE_BASE. In D4, say that the script diffs the branch against that commit to find an added or edited note. |  | severity? should-fix 0.64 | unmet-requirement |
| R-6 | plan-edges | should-fix | in-change | D1 keeps every auto level below major, but changie init sets Changed and Removed to auto: major, and no task changes them or tests it. A probe with Changie 1.27.0 batched a Changed note after v0.1.0 as v1.0.0. | design.md > D1: The layout of `changie init`, with the versions of the tags — "The `auto` levels stay below 1.0.0: no kind raises the major number." | In task 1.1, set `auto: minor` for Changed and Removed in `.changie.yaml`. Add `auto_levels_stay_below_major` to `crates/mu-cli/tests/changelog.rs`. It runs `changie batch auto --dry-run` on a copy with one Changed note and one Removed note at v0.2.0, and asserts that the header is v0.3.0. Verify with `cargo nextest run -p mu-cli --test changelog --locked`. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | The body check of lint:changes has no planned inputs past missing and empty. A probe showed that yq prints the text `null` for a missing body and keeps a body of spaces, and Changie accepts both. A note with `body: "  "` or `body: null` can pass a check written as an emptiness test. | specs/developer-workflow/spec.md > Requirement: Change notes are checked — "IF a note cannot be read or has no body, THEN the task SHALL fail." | Give `the_notes_check_refuses_a_bad_tree` one case for each body edge: no `body` key, `body: ""`, `body: null`, `body: "   "`, and an empty block scalar `body: \|`. Each case asserts a failure. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | No test runs lint:changes on an unreleased directory that holds only `.gitkeep`. That is the tree after task 1.1 and after every release. A shell loop over `.changes/unreleased/*` gets the bare pattern there and can refuse a good tree. The good-tree scenario always adds a note. | specs/developer-workflow/spec.md > Scenario: A good tree passes — "the script of `lint:changes` runs on the files of the repository, with a well formed note added" | Make `the_notes_check_takes_a_good_tree` run the script twice: once with a note added, and once on the copy with only `.gitkeep` in `.changes/unreleased/`. Assert success both times. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | No planned case has a body with CRLF line ends, which GitHub keeps for a body written in the web form. Then the line `Changelog: none` ends in a carriage return, and a check for 'text after none' counts it as a reason. | specs/developer-workflow/spec.md > Scenario: An exception with no reason — "the body holds a line `Changelog: none` and no reason, or the words are only inside a longer line" | In `a_change_that_a_user_sees_needs_a_note`, run the body cases with `\\r\\n` line ends too. `Changelog: none\\r\\n` must fail, and `Changelog: none, a typo\\r\\n` must pass. |  |  | wrong-behaviour |
| R-10 | plan-edges | should-fix | in-change | ped-5: The requirement asks for a note on 'a `!`' anywhere in the title, but conventional commits mark a breaking change only before the colon. No scenario passes a title with `!` in its description, such as `docs: warn louder!`. A script that matches `*!*` then asks for a note.; ped-6: The requirement fails a `fix` or `!` title with no note, and the scope scenario passes `fix(deps): x`. No artifact says which rule wins for `fix(deps)!: x` or `feat(ci)!: x`, and no test passes that edge. The requirement sentence also leaves out the scope exemption that its scenario holds. | specs/developer-workflow/spec.md > Requirement: A change that a user can see has a note — "IF the title has the type `feat`, `fix` or `perf`, or a `!`, and the branch adds no note" | ped-5: State that the `!` comes right before the colon. Add the title `docs: warn louder!` to `a_change_that_a_user_sees_needs_a_note` as a title that needs no note, next to `feat(tui)!: x`, which needs one.; ped-6: Write the scope exemption, and its order against `!`, into the requirement sentence. Add `fix(deps)!: x` to `a_change_that_a_user_sees_needs_a_note` with the result that the requirement states. |  |  | wrong-behaviour |
| R-11 | plan-edges | should-fix | in-change | Task 3.1 adds the exception line to the pull request template, whose other lines are list items such as `- Closes #`. The check refuses the words inside a longer line. No case decides whether `- Changelog: none, reason` passes, so the template can give a form that the check refuses. | .github/pull_request_template.md:7 — "- Closes #" | Decide whether a list marker before `Changelog: none` is accepted. Add the exact line of the template, and the same line with `- ` before it, to `a_change_that_a_user_sees_needs_a_note`, each with its result. |  |  | wrong-behaviour |
| R-12 | plan-fit | should-fix | in-change | The plan has changelog.rs run task scripts the way build_task.rs does, but that code is private to build_task.rs, so the new file gets a second copy of it. | design.md > Reuse — "run a script of a task as `crates/mu-cli/tests/build_task.rs` does" | In design.md and task 2.1, move the run of a task script (read `run` from mise.toml, `/bin/sh -c`, cleared environment) into a helper of tests/support/mod.rs, and call it from build_task.rs and changelog.rs. |  |  | drift |
| R-13 | plan-edges | suggestion | in-change | In CI the checkout of a pull request is its merge commit. A diff from `CHANGE_NOTE_BASE` to that commit with two dots also counts notes that landed on main after the base commit, so a branch with no note can pass. | specs/developer-workflow/spec.md > Requirement: A change that a user can see has a note — "CI SHALL run it for each pull request, with the title, the body and the base commit." | Diff from the merge base (`git diff --name-only "$CHANGE_NOTE_BASE"...HEAD`), and add a case to `a_change_that_a_user_sees_needs_a_note` where the base branch gains a note after the branch point. |  | severity? should-fix 0.69 |  |
| R-14 | plan-edges | suggestion | in-change | A branch that deletes a note shows that file in a name-only diff. No scenario says whether a deleted note counts, and `## Not covered` does not list it. | specs/developer-workflow/spec.md > Scenario: A feature with a note — "the branch adds or edits a file `.changes/unreleased/*.yaml`" | Count only added or modified files, for example with `git diff --diff-filter=AM --name-only`. Add a `feat: x` case whose branch only deletes a note, and assert a failure. |  | severity? should-fix 0.76 |  |
| R-15 | plan-edges | suggestion | in-change | I3 holds over every title and body, an unbounded domain. A fixed list of payloads misses a quoting form. | design.md > Invariants — "I3: No title and no body of a pull request runs as shell code." | Next to the named payloads (`$(touch pwned)`, backticks, `;touch pwned`, a leading `-n`, a newline), make `a_title_and_a_body_are_never_code` a `proptest!` over printable strings with `$`, backticks, quotes and `;`, as `crates/mu-cli/tests/cli.rs` does. Assert that no marker file appears in the working directory. |  |  |  |
| R-16 | plan-fit | suggestion | in-change | The changelog tests need a temporary copy of repository files with one thing broken, and the plan does not name TreeCopy, the existing helper for that. | specs/developer-workflow/spec.md > Requirement: A merge writes the workspace version — "a new version is batched and merged in a copy of the repository files" | Name TreeCopy in the Reuse row and build the trees of changelog.rs with it (append_file, replace_in_file). If it needs a constructor for a list of files, add it to TreeCopy, not to changelog.rs. |  |  |  |
| R-17 | plan-fit | suggestion | in-change | D4 models `Changelog: none` on `Closes: none` but does not name the existing matcher of that line, which ignores case and allows list and quote markers. | design.md > D4: The requirement of a note is a task that reads the title — "The body line `Changelog: none` follows the line `Closes: none` of this repository." | State in D4 that the shell matcher takes the same prefix and case rules as CLOSES_NONE of audit.py, or why it is stricter. |  | severity? should-fix 0.69 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 218675d9a8fb9c74bfe926be973a96c6343aa35c | 35f8e50329b40713fc15f2544ff574d8f751442849a7586a46c5a7ac2be24209 | 1d5e547f36ef | changes-requested | 17 | 0 | 0 | 0 |  |

## Judge

judge: 34 questions, 0.001 USD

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

- plan-approach: The row 'A change that a user can see has a note' names D6, the version policy, which produces nothing of that requirement. D4 and D5 carry it alone.
- plan-approach: The Reuse section says the mise manager of Renovate reads the Changie pin through its registry. This review did not check against Renovate's documentation whether that manager supports the short name changie. renovate.json has no custom manager for it.
- plan-approach: D2 (the replacement anchored at [workspace.package], with Cargo.toml lines 6 and 7 adjacent at head), D3 (batch dry run, yq, file-name loop, merge dry run compared with CHANGELOG.md) and the hook step of D5 produce their requirements as the map claims.
- plan-approach: Verified at head: the one-task-per-step test in repo_config.rs, the hook_gaps test, repo_file in support/mod.rs, build_task.rs running a task script with /bin/sh, the ci-ok needs list, the pull_request edited trigger, and the Closes: none line of AGENTS.md.
- plan-edges: I1: changie merge writes the newest version to [workspace.package] and no other line of Cargo.toml \| enforced at .changie.yaml replacements (task 1.1) \| boundary test a_merge_writes_the_workspace_version. Probe: merge --dry-run left Cargo.toml unchanged, and merge wrote only the version line.
- plan-edges: I2: CHANGELOG.md equals changie merge --dry-run \| enforced at mise.toml lint:changes \| boundary test the_notes_check_refuses_a_bad_tree (a line added). A compare through $(...) drops trailing newlines, so an added blank last line can pass. A byte compare such as diff or cmp avoids that.
- plan-edges: I3: no title and no body runs as shell code \| enforced at mise.toml lint:change-note through env variables \| boundary test a_title_and_a_body_are_never_code, with no payloads named (ped-9).
- plan-edges: I4: every note has a non-empty body \| enforced at mise.toml yq step \| boundary test the_notes_check_refuses_a_bad_tree for missing and empty only (ped-2).
- plan-edges: I5: .changes/unreleased/ holds only .gitkeep and *.yaml \| enforced at mise.toml shell loop \| boundary test the_notes_check_refuses_a_bad_tree (note.yml). The empty directory has no test (ped-3).
- plan-edges: I6: no kind raises the major number before 1.0.0 \| enforced at none \| boundary test none (ped-1).
- plan-edges: I7: a feat, fix, perf or ! title with no note fails, except for the listed scopes and a Changelog: none line \| enforced at mise.toml lint:change-note \| boundary test a_change_that_a_user_sees_needs_a_note (ped-4 to ped-8).
- plan-edges: I8: the steps before a commit call lint:changes \| enforced at hk.pkl \| boundary test hooks_call_the_tasks in repo_config.rs. hook_gaps checks the command text only, so a glob that misses .changes/ passes it.
- plan-edges: I9: the commits job runs lint:change-note with PR_TITLE, PR_BODY, CHANGE_NOTE_BASE and the full history \| enforced at ci.yml \| boundary test ci_requires_a_change_note.
- plan-edges: Probes ran Changie 1.27.0 and yq in a copy under the handoff directory (probe/t): batch patch --dry-run passes on an empty unreleased directory and on a note with no body; batch auto turns a Changed note after v0.1.0 into v1.0.0; yq '.body' prints null for a missing body.
- plan-edges: The MODIFIED requirement Hooks call the tasks adds lint:changes and drops no check of the current spec.
- plan-fit: repo_config.rs `task_of` also reads a task from mise.toml but does not run it, so pfi-1 counts one existing copy of the script runner, not two.
- plan-fit: The other Reuse rows hold: the hk step, the commits job step, the Changie pin and the docs page follow the closest pattern.
- plan-fit: No existing parser of a title's type and scope was found: lint:pr-title only validates the format with `hk util check-conventional-commit`.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"the 0.1.0 entry"] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.77 | The goal and What Changes ask for a 0.1.0 entry, but no requirement of the delta spec states it. Only D1 and task 1.1 make it, so nothing holds the built CHANGELOG.md to it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"version 0.2.0"] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.79 | The goal asks for the version 0.2.0, but no requirement states the workspace version. 'A merge writes the workspace version' says only what a merge writes, and a merge of v0.1.0 writes 0.1.0. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"documentation: the Contributing pages under docs/, AGENTS.md, and any page"] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | The goal and What Changes ask for documentation of the notes, the versions and the release steps. No requirement states it, and task 4.1 says it covers none. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The kinds are those of Keep a Changelog. Before 1.0.0, `changie batch auto` raises the minor number for `Added`, `Changed`, `Deprecated` and `Removed`, and the patch number for `Fixed` and `Security`."] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.74 | The version policy of What Changes has no requirement: the auto levels of the kinds before 1.0.0 and the minor or patch number of a release. D1 and D6 state it, but no requirement does. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: CI runs the requirement"],"the checkout of that job has the full history"] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.64 | The scenario asks for a full-history checkout and a base commit in CHANGE_NOTE_BASE. D4, D5 and task 3.1 add only a step: D5 says the commits job already has what it needs, but its checkout is shallow. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D1: The layout of `changie init`, with the versions of the tags"],"The `auto` levels stay below 1.0.0: no kind raises the major number."] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | D1 keeps every auto level below major, but changie init sets Changed and Removed to auto: major, and no task changes them or tests it. A probe with Changie 1.27.0 batched a Changed note after v0.1.0 as v1.0.0. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: Change notes are checked"],"IF a note cannot be read or has no body, THEN the task SHALL fail."] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | The body check of lint:changes has no planned inputs past missing and empty. A probe showed that yq prints the text `null` for a missing body and keeps a body of spaces, and Changie accepts both. A note with `body: "  "` or `body: null` can pass a check written as an emptiness test. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Scenario: A good tree passes"],"the script of `lint:changes` runs on the files of the repository, with a well formed note added"] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | No test runs lint:changes on an unreleased directory that holds only `.gitkeep`. That is the tree after task 1.1 and after every release. A shell loop over `.changes/unreleased/*` gets the bare pattern there and can refuse a good tree. The good-tree scenario always adds a note. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Scenario: An exception with no reason"],"the body holds a line `Changelog: none` and no reason, or the words are only inside a longer line"] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | No planned case has a body with CRLF line ends, which GitHub keeps for a body written in the web form. Then the line `Changelog: none` ends in a carriage return, and a check for 'text after none' counts it as a reason. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: A change that a user can see has a note"],"IF the title has the type `feat`, `fix` or `perf`, or a `!`, and the branch adds no note"] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | ped-5: The requirement asks for a note on 'a `!`' anywhere in the title, but conventional commits mark a breaking change only before the colon. No scenario passes a title with `!` in its description, such as `docs: warn louder!`. A script that matches `*!*` then asks for a note.; ped-6: The requirement fails a `fix` or `!` title with no note, and the scope scenario passes `fix(deps): x`. No artifact says which rule wins for `fix(deps)!: x` or `feat(ci)!: x`, and no test passes that edge. The requirement sentence also leaves out the scope exemption that its scenario holds. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path",".github/pull_request_template.md",7] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | Task 3.1 adds the exception line to the pull request template, whose other lines are list items such as `- Closes #`. The check refuses the words inside a longer line. No case decides whether `- Changelog: none, reason` passes, so the template can give a form that the check refuses. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"run a script of a task as `crates/mu-cli/tests/build_task.rs` does"] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | The plan has changelog.rs run task scripts the way build_task.rs does, but that code is private to build_task.rs, so the new file gets a second copy of it. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Requirement: A change that a user can see has a note"],"CI SHALL run it for each pull request, with the title, the body and the base commit."] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.69 | In CI the checkout of a pull request is its merge commit. A diff from `CHANGE_NOTE_BASE` to that commit with two dots also counts notes that landed on main after the base commit, so a branch with no note can pass. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Scenario: A feature with a note"],"the branch adds or edits a file `.changes/unreleased/*.yaml`"] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.76 | A branch that deletes a note shows that file in a name-only diff. No scenario says whether a deleted note counts, and `## Not covered` does not list it. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I3: No title and no body of a pull request runs as shell code."] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | I3 holds over every title and body, an unbounded domain. A fixed list of payloads misses a quoting form. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Requirement: A merge writes the workspace version"],"a new version is batched and merged in a copy of the repository files"] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  |  | The changelog tests need a temporary copy of repository files with one thing broken, and the plan does not name TreeCopy, the existing helper for that. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The requirement of a note is a task that reads the title"],"The body line `Changelog: none` follows the line `Closes: none` of this repository."] | fixed | d371d99b21a1647e768c72d2626af818b80cb8ee | 1 |  | severity? should-fix 0.69 | D4 models `Changelog: none` on `Closes: none` but does not name the existing matcher of that line, which ignores case and allows list and quote markers. |
