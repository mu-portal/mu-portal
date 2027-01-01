# Proposal

This change is tracked by issue #1252.

## Why

Entire records each agent session of this repository. It also makes a trail for each pull request, and two review agents of Entire read each push. A trail is a work item of Entire that holds an intent, the branches of the work, the sessions and the findings of the review agents. The rules of the project use none of this. The only instruction that names Entire is the check for live sessions, and the findings of the review agents stay open with no reader. The Project shows no issue at In progress while four lanes work, because the step that sets the value is a step by hand.

The file `explore.md` of this change holds the facts, the choices of the owner and the options that were not chosen.

## What Changes

- One trail tracks the work on one issue while the work runs. When the work starts, the lane makes the trail, and the first line of its intent is `Issue: #<number>`. The lane links each later branch of the issue to the same trail. The issue and the Project keep the backlog and the order.
- The pull request of a change is a draft while the lane builds. After the tests, the implementation review and the suite review pass, and no finding of Medium or higher is open on the trail, the lane marks the pull request ready with `entire trail ready`. Then `ci-ok` must pass, and the label `review-ready` starts CodeRabbit as today.
- The findings of the review agents of Entire become a required step. The lane fixes a finding and resolves it, or it dismisses the finding with a reason after the owner agrees. The lane handles a finding of Low alone.
- Two custom review agents of Entire join the two presets: one for the rules of the project, and one for the risk of a change to stored data, callers, scopes, keys and secrets. A lane starts each one by hand at the ready point. The text that each agent follows is a file of the repository.
- A comparison of the findings of Entire with the findings of CodeRabbit runs for five pull requests that implement a change. One issue with the label `kind:decision` collects the counts. Then the owner decides about CodeRabbit.
- The gates of Entire are on as a report of what is ready. GitHub still merges, under the checks `ci-ok` and `merge-gate`. The owner arms the auto-merge of GitHub or merges by hand, and an agent does neither.
- At the start of a task, a lane reads the intents of the running sessions with `entire session intents`. The check for live streams stays as it is.
- The tracking audit reads the trails. It reports an issue at In progress that no running trail names, a running trail that names an issue that waits at Parked or Next or is not on the board, and two running trails that name one issue. A running trail that names a Done issue is no gap, because the branch of an archive joins the trail of its issue.
- A new Contributing page, "Entire", holds these rules. The pages "Review and merge" and "OpenSpec and the GitHub Project" change with it, and a new decision page records the choice. `AGENTS.md` and the apply guidance in `openspec/config.yaml` point to the new page.
- The step that sets In progress by hand stays in this change. A later edit removes it, after an automation sets the status from the events of a pull request.

### Choices that the owner will notice

- The first line of the intent of a trail is `Issue: #<number>`. The audit reads only this form.
- The title of a trail is a conventional commit title, because Entire uses it as the title of the first draft pull request. For a branch that joins the trail later, Entire uses the name of the branch as the title. The job `commits` of CI then fails until the lane corrects the title.
- The limit for findings is Medium. A pull request with an open finding of Medium, High or Critical does not get the label `review-ready`.
- If the fix of a finding brings a new finding of Medium or higher two times, the lane stops and asks the owner.
- A stale finding of a preset does not count. Entire marks a finding as stale after a push changes its code, and a preset reads the new commit again. No push starts a custom agent again, so the lane resolves or dismisses each open finding of a custom agent from Medium, also a stale one.
- The rule about findings holds for each pull request that an agent works on, but not for a pull request of Renovate. The two custom agents run only for a pull request that implements a change, as the CodeRabbit review does. For any other pull request they run only if the owner asks.
- The two presets run at each push and cost nothing within the fair use of Entire. A custom agent costs credit, so no push starts it. A lane starts it with `entire trail rerun-review --agent <id>`. The owner chooses its model and its budget.
- At a limit of the review agents, the lane tells the owner. Nobody turns on a paid agent without the owner.
- The gates report only: findings from Medium, the check `ci-ok`, and whether the branch is up to date. The human review gate is off. No gate stops a merge on GitHub.
- The push trigger of the two presets leaves out the branches of Renovate.
- The audit reads the project of Entire from the variable `MU_ENTIRE_PROJECT`, with the default `gh/mu-portal`. If the audit cannot read the trails, it prints one line that starts with `trails-not-read` and gives the reason, reports the other gaps, and exits with status 1.
- An intent, a title and a finding hold nothing private, because nothing shows who can read a trail besides a person with a login of Entire.
- CI does not change. It runs for a draft as for a ready pull request, so a lane pushes a finished unit of work, and not each small step.

### Untested items

- Nothing shows who can read the trails of this project. The rule about private text is the guard.
- Nothing shows how long the two presets stay free.
- Nothing shows whether the workflow of the Project that sets In review for a linked pull request also acts on a draft. The design has a task that tests it with the pull request of this change.

### Not in this change

- The automation that sets In progress, In review and Done from the events of a pull request. It belongs to the app that posts the status `merge-gate`, which is not in this repository.
- A check of the gates of Entire before a merge. It belongs to the same app.
- A plugin of Entire.
- The fields of a handoff record that name a trail and a session. The skills that write and read a handoff are in another repository.
- A test of the command `entire review` with its verdict on the trail. It is a spike of its own.
- A change to CI, to the git hooks or to the settings of CodeRabbit.

The tasks of this change open one issue for each of the first, second, fourth and fifth item, and one issue that asks to read the use of the CI runners again after a month.

### Where the change differs from the convention

- A project usually keeps the state of a piece of work in one tracker. Here the trail holds the running work and the issue holds the backlog, because a trail has no milestone, no label and no order.
- A gate of Entire usually stops a merge. Here it is a report, because Entire cannot merge a repository that it mirrors from GitHub.
- A review agent usually gets its instructions in the settings of the review service. Here each custom agent reads its text from the checkout, and that text points to the pages, so that a rule has one place.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the apply guidance also names the page for Entire, and the tracking audit compares the running trails with the issues and the Project.

## Impact

- `.agents/skills/tracking-audit/audit.py`, `test_audit.py` and `SKILL.md`: the trail checks and their tests.
- `openspec/config.yaml`: the apply guidance.
- `.github/pull_request_template.md`: the comment about the line `Closes`, only if the test of the Project workflow shows that a draft must write `Part of`.
- `AGENTS.md`: one pointer to the new page. The block that `entire stream init-agents` writes does not change.
- `docs/src/content/docs/contributing/`: the new page `entire.md`, and the pages `review.md` and `openspec.md`.
- `docs/src/content/docs/decisions/`: a new page for the decision.
- `.agents/review/`: the two texts of the custom agents.
- The settings of Entire for the project, which only the owner can change: the two custom agents, the branch filter of the presets and the gates.
- No Rust code, no stored data and no dependency changes. No user of `mu` can see the change, so it needs no change note.
