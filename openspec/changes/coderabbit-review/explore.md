---
name: coderabbit-review
mode: short
status: adopted
recall: done
---
# Exploration: coderabbit-review

## Problem

Question: When does a pull request get its CodeRabbit review, who starts it, and what happens with the result before the merge?

Why: A review can cost money or use up a limit. The owner wants it as the last step before the merge, and only for a significant pull request.

If nothing is done: Each session decides alone. A review runs on work that still changes, or a merge happens on a check that passed with no review.

- K1: The rules of `main` do not change: one required check, `ci-ok`, no required approval, and each thread resolved.
- K2: The owner merges. No agent merges.
- K3: The state of the CodeRabbit account stays out of the repository, the issues and the pull requests.
- K4: The skills `pr-triage`, `pr-watch` and `suite-review` live in another repository, and this change does not edit them.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The label `review-ready` alone starts a review in this repository | The agent must ask with a comment each time | tested | Pull request 760: label at 23:30:22 UTC, review status `reviewing` at 23:30:27 UTC. The CodeRabbit page on when reviews run says that a repository with few stars can need a manual start, so C6 keeps a fallback | none: the page of C8 holds it |
| A2 | A passing CodeRabbit check does not prove that a review ran | The agent could read the check alone | tested | The CodeRabbit pages on limits and on path filters: a rate limited review and a review with no files to read both pass | none: the page of C8 holds it |
| A3 | A push to a pull request that has the label starts one more review | The label can stay with no effect on the use | tested | The CodeRabbit page on when reviews run: incremental review is on by default, and it pauses after five reviewed pushes | none: the page of C8 holds it |
| A4 | A standing change request of CodeRabbit blocks the merge, although `main` requires no approval | The owner could merge past it | accepted | engram n03tr9gc1y, measured in another repository of the owner; not measured here | n03tr9gc1y |
| A5 | CodeRabbit approves only after a completed review of the latest commit, with each required thread resolved | A fix needs no second review | tested | The CodeRabbit page on automatic approvals | none: the page of C8 holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which pull request gets a review? | The one that implements an OpenSpec change. Any other one only when the owner asks | operator | no | yes | yes |
| C2 | Who adds the label, and when? | The agent that works on the pull request, as its last step: `ci-ok` is green, the implementation review and the suite review are done, their findings are handled, and no push is planned | operator | no | yes | yes |
| C3 | Do later pushes get a review? | Yes. Stopping them is an explicit choice | operator | no | yes | yes |
| C4 | How does somebody stop them? | Remove the label. No new label | agent | no | yes | yes |
| C5 | Do approvals and change requests of CodeRabbit stay on? | Yes, and a second review after a major finding is allowed | operator | no | yes | yes |
| C6 | What if the label starts no review? | After 10 minutes, one comment `@coderabbitai review` | agent | no | yes | yes |
| C7 | What happens at the limit? | Wait for an hour at most, ask one more time, never pay, then report to the owner | operator | no | yes | yes |
| C8 | Where do the rules live? | A new Contributing page, "Review and merge". `openspec/config.yaml` and `AGENTS.md` point to it | agent | no | yes | yes |
| C9 | Where do the settings live? | In the web settings of CodeRabbit, with no `.coderabbit.yaml`. The page says what they must be | operator | no | yes | yes |
| C10 | What happens with the findings? | The agent uses `pr-triage`, publishes the confirmed fixes in one push with no question, replies and resolves. It asks the owner once about all others | operator | no | yes | yes |
| C11 | What proves that the review ran? | The review status is completed for the latest commit. The check alone is no proof | agent | no | yes | yes |
| C12 | Which files does CodeRabbit skip? | `openspec/changes/`, `.changes/`, `CHANGELOG.md`, `docs/src/assets/diagrams/` and the generated `openspec*` skills, beside its default list. The owner asked for the filters, and the agent chose the list | agent | no | yes | yes |
| C13 | Does the change add a requirement or a test? | No. It changes documents and guidance, and no behavior of `mu` | agent | no | yes | yes |
| C14 | Which phase does it serve? | Phase 2 | operator | no | yes | yes |
| C15 | Which rules of the project does CodeRabbit get? | The Contributing pages and the telemetry decision page as code guidelines, each for the paths that it governs. Review details are on, so that a review names the guidelines that it used. No path instructions and no custom checks | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The change stores no name, key or format of `mu` |
| adds | yes | The repository has no page on review and merge, and no paid review step |
| hard | no | Each choice is a text or a web setting, and one edit takes it back |
| visible | yes | The owner sees the label, the review and the approval on each pull request |
| breaks | no | No check, rule or setting of `main` goes away |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Start an automatic review of a pull request late and seldom | adopt | when reviews run label; automatic approvals; path filters; review limits | https://docs.coderabbit.ai/pr-reviews/which-files.md | CodeRabbit starts a review on a label and skips files by pattern, so the project writes no workflow and no script |

## Walkthrough

1. The agent finishes the tasks of a change. The implementation review and the suite review pass, and the agent opens the pull request with `Closes #<number>`.
2. `ci-ok` turns green. The agent adds the label `review-ready`.
3. CodeRabbit shows "Review in progress", and then its findings as threads.
4. The agent checks each finding, pushes all confirmed fixes at one time, replies and resolves. It asks the owner one question about the rest.
5. The push starts a second review. CodeRabbit approves the latest commit.
6. The agent tells the owner that the pull request is ready. The owner merges.

At step 3 the limit can stop the review. The check still passes, so the agent reads the review status, waits, asks one more time, and then reports.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A5; nothing is stored, so no name is renamed or moved | none |
| old-data | Pull request 760, which has the label before the page exists: the rules hold for it from the merge of the page on | none |
| evidence | C15 against the CodeRabbit page on code guidelines and the settings schema; A1 against the label event and the review status of pull request 760; A2, A3 and A5 against the pages of CodeRabbit; A4 comes from another repository, so it is accepted and not tested | none |
| cells | C1 to C15: each one is a text or a web setting | none |
| undecided | ## Walkthrough steps 1 to 6 and the limit case | O1 |
| unasked | C12: the owner asked for the filters in the conversation | none |
| prior-art | P1 and its source | none |
| contradiction | C3 and C7: a fix after a major finding needs a second review, and the limit can hold it | O2 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C10 | `pr-triage` asks before it publishes a fix, if `pr-watch` started the pass. Then C10 does not hold | fixed | The page states the standing yes of the owner for confirmed fixes. The design names the edit of the skill as work outside this repository | no |
| O2 | C5 | A change request can stay while the limit holds the second review, so the pull request waits | fixed | C10 sends all fixes in one push, so one more review is enough, and C7 ends the wait with a report to the owner | no |

## Not yet specified

None.
