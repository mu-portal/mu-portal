---
title: OpenSpec and the GitHub Project
description: Where the content of the work lives, and where its status lives.
sidebar:
  order: 5
---

Two tools hold the work. OpenSpec holds the content. The GitHub Project named "mu-portal" holds the status.

## OpenSpec

`openspec/specs/` holds the requirements of each capability. `openspec/changes/` holds each change in progress: its proposal, its spec deltas, its design, its tasks and its review.

It also holds draft changes. A draft change is a folder with a proposal and no other artifact. It records an idea before the work starts.

- The file `openspec/config.yaml` holds the project context and the rules for each artifact.
- A change gets a plan review before the work starts and an implementation review before the archive.
- A change that makes a project-wide decision adds or edits a page in the Decisions section in the same change.

## GitHub Project

Each issue of the repository is an item in the Project. Each change and each spike is one issue. The Project gives each item two fields:

- Status: Parked, Next, In progress, In review or Done.
- Priority: P0, P1 or P2. The part "Priority" below gives the meaning of each value.

### Setup

The Project is a user project with one board view grouped by Status. It has the single-select fields Status and Priority, with the values above. These built-in workflows are on:

| Workflow | What it does |
|---|---|
| Auto-add to project | Adds each new issue and pull request of the repository |
| Auto-add sub-issues to project | Adds each sub-issue of an issue in the Project |
| Item added to project | Sets Parked |
| Item reopened | Sets Next |
| Item closed | Sets Done |
| Pull request linked to issue | Sets In review, also for a draft pull request |
| Pull request merged | Sets Done |
| Auto-close issue | Closes an issue that you set to Done |

The `gh` CLI needs a login with the `project` scope to read or change the Project.

### Rules of the status

- Several changes can be in progress at a time. Each one works in its own workspace, which `agent-workspace open` makes.
- While the work on an issue runs, one trail of Entire names the issue. The page [Entire](/contributing/entire/) says how to make the trail.
- Two changes in progress do not edit the same files. If a change needs the files of another one, it waits in Next until that one merges.
- Only one spike is in progress at a time.
- A new idea becomes a Parked issue. It does not become a task in an open change.
- If the issue of a draft change is Parked or Next, the draft change can still be on `main`. Its pull request names the issue with `Part of #<number>`, so the status does not change.
- A draft change is not in progress. When the work starts, set the status of its issue to In progress. Then write the other artifacts.
- `openspec validate` reports a draft change as bad, because a draft change has no spec delta.
- The owner reads the Parked issues at the end of each phase.
- The acceptance outcome of a phase decides that the phase is done. A finished task list does not.

### What sets the status

The workflows of the Project set most of the status. You set the rest by hand.

| Event | Status |
|---|---|
| An issue opens in the repository | The Project adds it as Parked |
| A pull request links to the issue, as a draft or as a ready pull request | In review |
| The issue closes | Done |
| The issue opens again | Next |
| You choose the next item. For a change, it is the next change in the order of the plans | Next, by hand |
| The work starts | In progress, by hand |

The Project does not tell a draft from a ready pull request. Entire opens the draft pull request of an issue after the first commit of the work. So In review means that the issue has a pull request, and the draft state of that pull request shows whether the lane still builds.

To set a field from the shell, use `gh project item-edit` with the id of the item, the field and the option. `gh project field-list` prints the ids of the fields and their options.

A pull request names its issue with `Closes #<number>` in its body. A draft pull request writes the same line from the start. The merge then closes the issue, and the Project moves it to Done. A pull request that belongs to an issue but does not finish it writes `Part of #<number>`. Examples are an archive and a follow-up to merged work. Only a trivial fix, such as a typo or a format change, writes `Closes: none` and the reason. Dependency updates from Renovate need no line, because the Dependency Dashboard tracks them.

### Labels and milestones

Each issue has one kind label or one type label.

- Kind labels: `kind:change`, `kind:spike`, `kind:decision`, `kind:docs`, `kind:plan`, `kind:idea`, `kind:followup` and `kind:chore`. A `kind:chore` issue is repository or tooling work with no OpenSpec change.
- Type labels: `bug`, `test`, `enhancement`, `refactor`, `dependencies`, `spec-needed` and `games-failed`. Only the workflow that reports a failed weekly run of the live game tests gives the label `games-failed`.

An issue can also have a theme label, such as `theme:surfaces`, which joins the issues of one idea across kinds and phases.

The milestone of an issue is the phase that it serves. An issue with no milestone is not planned for a phase yet. A change that closes gets the milestone of its phase.

Each phase has a plan issue with the label `kind:plan` and the milestone of the phase. The sub-issues of the plan are the changes of the phase, in order. GitHub allows 100 sub-issues for one issue. If the plan is full, open a further plan issue with the same label and milestone. Say in its body which issue it continues, and name the new issue in the body of that one. Do not move a sub-issue out of the full plan. The order of the changes is then the sub-issues of each plan, the plan with the lower issue number first. If a change needs another change first, the issue of the first change blocks the issue of the second, as a GitHub issue dependency. The next change is the first open sub-issue in that order that no open issue blocks. A plan issue holds no status, because the Project holds it. So an archive does not edit a plan.

### Priority

The priority says how soon an item must be done. It is set on each issue at Next, and on each themed parent issue.

| Value | Meaning |
|---|---|
| P0 | The current phase cannot close without it, or it breaks the use of `mu` |
| P1 | Next in line: in the current phase, or the first work of the next phase |
| P2 | Later work |

A sub-issue with no priority takes the priority of its parent.

### Dependencies

When an issue needs another issue first, the first issue blocks the second, as a GitHub issue dependency. This holds for each kind of issue, not only for changes. An issue with an open blocker does not go to In progress.

### How to choose the next item

1. Take the items at Next.
2. Drop each item that an open issue blocks.
3. Take the item with the highest priority. Between two changes of the same priority, take the first one in the order of the plans.

### Follow-up issues

A review can defer rows to follow-up issues. Each follow-up issue gets the label `kind:followup`. If the acceptance outcome of the current phase needs it, it gets the milestone of that phase. Otherwise it has no milestone until the end of the phase.

### The end of a phase

When every change in each plan of the phase closes, the owner triages the open issues before the phase closes:

1. Run the audit.
2. Read each open issue of the milestone of the phase, and each Parked issue with no milestone.
3. Keep in the phase only the issues that the acceptance outcome needs. Set each one to Next and give it a priority.
4. Group the other follow-up issues into themed parent issues with sub-issues, so that no deferred row is lost. A parent gets the milestone of the phase that will do its work, or no milestone. Its sub-issues get the same milestone.
5. Write the close-out order in a part "Close-out" of the last plan issue of the phase.
6. Open one acceptance issue with the label `test`, for the acceptance outcome of the phase. The issues that the outcome needs first block it.
7. Read the ideas, and give each one a milestone or leave it Parked.

After the acceptance issue closes, the phase is done. Close each plan issue of the phase and the milestone, and open the plan issue of the next phase.

### The audit

The project skill `tracking-audit` compares the Project, the labels, the milestones and the OpenSpec folders, and it lists each gap. The script needs `uv` and a `gh` login with the `project` scope. Run it after each archive and at the end of each phase:

```bash
.agents/skills/tracking-audit/audit.py
```
