---
name: change-macos-pr-select
mode: short
status: adopted
recall: done
---
# Exploration: change-macos-pr-select

## Problem

Question: which pull requests need the job rust on macOS, and how does CI leave macOS out for the others in a safe way?

Why: one self-hosted runner does each macOS job of a pull request in about 7 minutes, one at a time. On 2026-12-29 a pull request waited 20 to 37 minutes for it.

If nothing is done: each pull request with code waits for that runner before it can merge.

- K1: a push to main runs both systems, and each commit of main keeps its own run.
- K2: a macOS leg that failed or was cancelled fails ci-ok.
- K3: each uncertain decision runs both systems.
- K4: no change to MACOS_RUNNER, the ruleset, or a setting of the repository or of a runner.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | a matrix can come from an expression that reads the output of an earlier job | the design needs a second job | tested | GitHub documentation, expressions: fromJSON with needs.job1.outputs.matrix | none: no choice is hard to undo |
| A2 | needs.rust.result is not success if one leg failed or was cancelled | ci-ok hides a failed leg | tested | runs 52660719774 and 52656722164: macOS cancelled, Linux passed, ci-ok failed | none: no choice is hard to undo |
| A3 | the filter action gives the list of the changed files that matched, with deleted files and both names of a moved one | the script misses a file | tested | README of the action, and src/git.ts at ceb8a2b8: git diff --no-renames --name-status | none: no choice is hard to undo |
| A4 | a search of the text finds each Rust file with a platform condition | a pull request skips macOS without a reason | tested | the pattern finds 18 files on 1dedb50c, the number of the issue; no module file stands under a condition of another file | none: a miss shows on main |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | how does CI know the Rust files that can differ by platform? | a script searches for the conditions at the time of the run | operator | no | no | yes |
| C2 | which other files need macOS? | each file outside the skipped paths and a short list of known folders, and each Cargo.toml and build.rs | operator | no | yes | yes |
| C3 | how does somebody ask for macOS by hand? | the line "Check on macOS: yes" in the description of the pull request | operator | no | yes | yes |
| C4 | how is macOS left out? | the matrix gets its systems from the decision, so ci-ok keeps its allowed skips | operator | no | yes | yes |
| C5 | when does an edit reuse an earlier result? | only with a macOS job where the pull request needs one, and a doubt runs both systems | operator | no | yes | yes |
| C6 | what does the release gate ask for? | a passed macOS job in the Rust check of main | operator | no | yes | yes |
| C7 | does a platform difference with no condition block a pull request? | no, it shows on main after the merge | operator | no | yes | yes |
| C8 | does a pull request of only skipped paths change? | no, it skips the job rust on both systems as today, also with the line of C3 | operator | no | yes | yes |
| C9 | does cfg(unix) count as a condition? | yes, it gives the 18 files of the issue | operator | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | the change stores no name, key or format |
| adds | no | a script of the job affected and a task for it exist already, and the matrix from an output is a feature of GitHub Actions |
| hard | no | a revert of the workflow, the scripts and the spec restores the old state |
| visible | yes | most pull requests show no macOS check |
| breaks | yes | it removes the macOS check from some pull requests |

## Walkthrough

1. Somebody opens a pull request that changes one test of mu-core with no cfg.
2. The job affected lists the file, finds no condition in it, and says that macOS is not needed.
3. The checks show rust (ubuntu-latest) and no macOS job. ci-ok passes.
4. The author expects a difference of the terminal, and adds the line "Check on macOS: yes" to the description.
5. The edit starts CI. The earlier result has no macOS job, so rust runs on both systems.
6. After the merge, the push to main runs both systems.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | a difference of the platforms with no condition reaches main | accepted | the operator approved the recommendation to accept this cost; the run of main fails, and the release gate refuses |
| R2 | a skipped leg hides a failed or cancelled one | designed-out | C4 leaves no skipped leg, and A2 shows that a cancelled leg fails ci-ok |
| R3 | an edit that takes back the request hides a failed macOS job | designed-out | C5: after a doubt both systems run |
| R4 | the saving is smaller than expected | accepted | the operator read the numbers: 161 of 255 commits of December still need macOS |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A4, C1 to C9 | none |
| old-data | the change stores nothing; an open pull request gets the new workflow with its next run | none |
| evidence | A1 to A4, R1 to R4 and the conversation | none |
| cells | C1 to C9 | none |
| undecided | walkthrough steps 1 to 6, R1 to R4 | none |
| unasked | Problem, K1 to K4, C6 | none |
| prior-art | no prior art section, because adds is no | none |
| contradiction | K1 to K4 against C1 to C9 | none |

## Objections

None.

## Not yet specified

None.
