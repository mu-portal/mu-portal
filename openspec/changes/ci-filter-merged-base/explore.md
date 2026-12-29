---
name: ci-filter-merged-base
mode: short
status: adopted
recall: done
---
# Exploration: ci-filter-merged-base

## Problem

Question: how does the job affected find the files that a pull request changes, after main got new commits?

Why: a change of only text must start no Rust build. The job runs for such a pull request after main moved, so the pull request waits for both Rust jobs.

If nothing is done: the requirement "CI skips the Rust job for a change of only skipped paths" stays broken for each pull request whose recorded base is behind the merged commit.

- K1: a pull request that changes code always runs the job rust.
- K2: the filter does not read the live list of files of the API.
- K3: each uncertain decision runs the job.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | the checked-out commit of a pull_request run is the test merge: its first parent is the commit of the base branch that it merged, and its second parent is the head | the base is wrong and the diff misses files | tested | the logs of runs 52584824708 and 51589450095 say "Merge <head> into <base>"; a depth 2 fetch of a real test merge resolves HEAD^1 and HEAD^2, and its diff holds the same number of files as the pull request | none: C1 is not hard to undo |
| A2 | with an empty token, the action at the pinned commit uses the input base for a pull_request event | the filter keeps the recorded base and runs the job | tested | src/main.ts of the action at ceb8a2b8 passes base to git.getChanges, and dist/index.js holds the same message | none: a false value only runs the job |
| A3 | an empty input base on a push leaves the comparison of a push as it is | a push could skip the check | tested | src/main.ts: with no base the action takes the default branch, and on a push to it compares the commit before the push; action inputs that are empty read as not set | none: C1 is not hard to undo |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | what does the filter compare the test merge with? | with the first parent of the test merge, given to the input base of the action; the checkout fetches depth 2 | operator | no | yes | yes |
| C2 | what happens when the second parent is not the head of the event? | the step gives no base, so the filter compares with the recorded base as it does today | operator | no | no | yes |
| C3 | do we read the file list from the API instead? | no, the requirement refuses the live list | agent | no | no | no |
| C4 | how does the change land? | one OpenSpec change in the pull request of the fix, which closes issue 1016; the archive follows in its own pull request | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | the change stores no name, key or format |
| adds | no | it uses a documented input of an action that the workflow already has, and a shell step |
| hard | no | a revert of the workflow and the spec restores the old state |
| visible | yes | a pull request of only text shows the job rust as skipped after main moved |
| breaks | yes | it replaces the rule that the filter step gets no base |

## Walkthrough

1. Somebody opens a pull request that changes one page under docs/.
2. main gets a commit that changes Rust code, and the author pushes again.
3. The job affected checks out the test merge, and takes its first parent as the base.
4. The filter log names that commit as the start of the comparison, and lists one file.
5. The job rust shows as skipped, and ci-ok passes.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | a change of code skips the Rust check | designed-out | the diff from the first parent to the test merge is each change that the merge makes to the tree under test; C2 keeps the old comparison for any other shape of the commit |
| R2 | a later release of the action ignores base for a pull request, as its action.yml already says | accepted | the operator read this before approving: the filter then compares with the recorded base, which runs the job without need and skips no check |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1, A2, A3, C1, C2 | none |
| old-data | the change stores nothing; open pull requests get the new workflow with their next run | none |
| evidence | A1, A2, A3, C1, C2, C4, R2 and the conversation | none |
| cells | C1, C2, C3, C4 | none |
| undecided | walkthrough steps 1 to 5, R1, R2 | none |
| unasked | Problem, C1 to C4 | none |
| prior-art | no prior art section, because adds is no | none |
| contradiction | K1 to K3 against C1, C2, C3 | none |

## Objections

None.

## Not yet specified

None.
