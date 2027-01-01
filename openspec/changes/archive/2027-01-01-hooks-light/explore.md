---
name: hooks-light
mode: short
status: adopted
recall: done
---
# Exploration: hooks-light

## Problem

Question: How do the git hooks become cheap while each check still runs in CI?

Why: The hooks cost much time for each commit and each push, and CI runs the same checks. Issue #1199.

If nothing is done: Each commit can wait for minutes of checks, and each push for a build in a new worktree.

- K1: CI stays the place where every check runs. No check gets weaker in CI.
- K2: `.github/workflows/ci.yml` changes only where needed. No Rust code changes.

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | Each check that leaves a hook has a step in CI for a pull request and for a push to main | A check no longer runs anywhere | tested | ci.yml job hooks runs lint:actions, lint:release, lint:changes, lint:specs, test:audit and test:scripts with no condition. test:scripts is `pytest scripts`, which holds both files of test:config. Job rust runs `mise run check`, job docs runs `mise run docs:check` | none: the code holds it |
| A2 | `hk check` in CI loses no step | The TOML, YAML or merge check stops in CI | tested | The only CI use is lint:files, which names the steps toml, yaml and merge-conflict, and they stay | none: the code holds it |
| A3 | If hk.pkl has no pre-push hook, an installed pre-push entry of hk does nothing | Each push of each clone fails | tested | hk 2.19.0 in a scratch repository: `hk run pre-push --from-hook` exits 0 with no such hook | none: a probe of one release |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | The hook before a push | Removed, with its steps check and docs | operator | no | yes | yes |
| C2 | The hook before a commit | Secret scan, cargo fmt, TOML, YAML syntax, merge markers | operator | no | yes | yes |
| C3 | The hook of the commit message | Stays | operator | no | yes | yes |
| C4 | What a contributor runs | The tests of what changed. `mise run check` stays as a task | operator | no | yes | yes |
| C5 | The task test:config, which no hook calls any more | It stays, to run by hand | agent | no | no | no |
| C6 | The Entire hooks | Not part of this change | operator | no | no | yes |
| C7 | The check of the branch of a test version | The page asks the owner to run `mise run check` on the branch before the tag | operator | no | yes | yes |
| C8 | The two comments of ci.yml that become false | Correct them. The pull request then runs the Rust job | operator | no | no | yes |

## Triggers

<!-- yes or no in each row. A no needs a reason -->

| trigger | answer | reason |
|---|---|---|
| stores | no | The change stores no name, key or format |
| adds | no | It only removes hook steps and changes text and one test |
| hard | no | A revert of one pull request brings the hooks back |
| visible | yes | Each commit and push behaves differently |
| breaks | yes | It removes a hook and seven steps |

## Walkthrough

A contributor changes a page and runs `git commit`. The hook scans the staged content for secrets, checks the format of the message and runs the fast checks that match the files. The contributor runs `git push`. hk runs nothing. The pull request starts CI, which runs each check.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A clone keeps the installed pre-push entry and its pushes fail | tested | A3 |
| R2 | A check loses its run in CI | tested | A1, A2 |
| R3 | A fault of macOS only reaches main, because a push from a Mac no longer runs the Rust check there | accepted | The operator said yes in round 1. The line `Check on macOS: yes` covers such a change, and the release pull request runs macOS |
| R4 | Nothing checks the branch of a test version | designed-out | C7 |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1, A3, ci.yml triggers | none |
| old-data | installed hook entries in .git/config, A3 | none |
| evidence | A1 to A3 against ci.yml, mise.toml and the probe | none |
| cells | C1 to C8 | none |
| undecided | Walkthrough, the test version branch in changelog.md | none |
| unasked | C5 | none |
| prior-art | no row | none |
| contradiction | C1 to C8, the question. C7 is a release step of the owner, so it does not contradict C4 | none |

## Objections

None.

## Not yet specified

None.
