---
verdict: approve
phase: plan
reviewed_at: 2026-12-14T03:31:52+00:00
head: d94d9a3106623efc1adde92842c82a2e8f0f2fc9
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 218675d9a8fb9c74bfe926be973a96c6343aa35c | 35f8e50329b40713fc15f2544ff574d8f751442849a7586a46c5a7ac2be24209 | 1d5e547f36ef | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | d94d9a3106623efc1adde92842c82a2e8f0f2fc9 | 04ea45aee10b5f477871346036ade8483150600b7b5e44f2cce3f47d17d326d1 | d10137ce742e | approve | 0 | 0 | 0 | 0 |  |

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
