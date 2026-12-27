---
name: ci-reuse-rust-result
mode: short
status: adopted
recall: done
---
# Exploration: ci-reuse-rust-result

## Problem

Question: How does an edit of the title or the description of a pull request stop running the job `rust` again, without a green `ci-ok` that hides a red Rust result?

Why: No file changed, so the job has nothing new to check, and it runs on two systems. The edit also cancels a run in progress, so the job starts from the beginning (issue #812).

If nothing is done: Each edit pays for the job on two systems.

- K1: The ruleset of `main` stays as it is. It requires the one check `ci-ok`.
- K2: An edit of the base branch sends the same event, and it can need the job `rust`.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A skipped job `rust` leaves a check run with the unexpanded matrix name, so it never replaces the result of a system | A skip counts as a result, or hides one | tested | The checks of pull request 933 show `rust (${{ matrix.os }})` as skipped, and `scripts/rust_check.py` states it | none: a fact about GitHub that the script and its tests will hold |
| A2 | The check runs of a commit list the jobs of each CI run, not only of the newest one | An older failure is invisible | tested | `commits/<sha>/check-runs?filter=latest` listed the jobs of runs 51979713155 and 51979872704 of one commit | none: a fact about GitHub that the script will hold |
| A3 | A run that was cancelled before the decision leaves `affected` and `rust` as cancelled | A cancelled run looks like no run | tested | Run 51979872704 lists `affected=cancelled` and the unexpanded `rust` as cancelled | none: a fact about GitHub that the script and its tests will hold |
| A4 | A passed result stays good enough after the base branch moved forward | An edit needs a new run of Rust | accepted | The ruleset has `strict_required_status_checks_policy: false`, so a pull request already merges with the result of an older base | none: no hard choice depends on it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Does an edit cancel the run in progress? | No. It waits for that run. Accepted: for about a minute the old green `ci-ok` shows before the new title is checked | operator | no | yes | yes |
| C2 | When does an edit skip `rust`? | Only if the newest result of each system for the commit passed | operator | no | yes | yes |
| C3 | What does a change of the base branch do? | It cancels the run in progress and runs `rust`, as today | operator | no | yes | yes |
| C4 | Do the jobs `docs`, `hooks` and `commits` change? | No. They run for each edit. Only `rust` is skipped | operator | no | yes | yes |
| C5 | Where does an edit read the earlier result? | The check runs of the commit, read by a Python script in `scripts/`. No cache entry and no new job | agent | no | no | no |
| C6 | What happens in a case of doubt: a failed check of this commit in another run, a newer cancelled run, an answer of GitHub that is not complete or not readable? | `rust` runs | agent | no | no | no |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The change writes nothing. It reads the check results that GitHub already keeps |
| adds | no | `scripts/rust_check.py` already reads the check runs of a commit, with the same helper |
| hard | no | A workflow, a script and tests, all reverted by one commit |
| visible | yes | An edit waits for the running CI, and the job `rust` shows as skipped |
| breaks | no | An edit still checks the title and the change note, and `ci-ok` keeps its rules |

## Not yet specified

None.

## Walkthrough

1. A push starts run 1. The job `rust` starts on two systems.
2. The author edits the description while run 1 runs. Run 2 shows as pending. Run 1 goes on.
3. Run 1 ends with a green `ci-ok`. Run 2 starts. The job `affected` reads the results of the commit, finds that each system passed, and answers that `rust` does not run.
4. Run 2 checks the title and the change note. Its `ci-ok` is green, or red for a bad title.
5. If run 1 had failed, step 3 finds the failure, so run 2 runs `rust` again, and its `ci-ok` shows the result.
6. If the edit changes the base branch, run 2 cancels run 1 and runs `rust`.

## Attack

| check | looked at | found |
|---|---|---|
| premise | C2, C5, A2: two pull requests can share one commit with different bases, so the newest result can be of another base | O1 |
| old-data | Commits with runs of the old workflow hold the same check run names | none |
| evidence | A1 to A4 against their commands, C1 to C4 against the answers of the owner | none |
| cells | C5 and C6 are reverted by one commit and change nothing that the owner sees | none |
| undecided | Walkthrough steps 1 to 6 against C1 to C6 | none |
| unasked | The problem asks only for `rust`, and C4 leaves the other jobs | none |
| prior-art | No verdict: the change adds nothing | none |
| contradiction | C2 and C6: C6 is the stricter case of C2, and both answer the question | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C2 | A pull request with a red result against `main` shares its commit with a second one against another base, which passes later. An edit of the first can then skip `rust` and show green | fixed | `filter=latest` keeps the newest attempt of each run, so a failure of another run stays visible (A2). C6 stops the skip for it | no |
