# Proposal

This change is tracked by issue #1252.

## Why

Entire records each agent session of this repository. It also makes a trail for each pull request, and two review agents of Entire read each push. A trail is a work item of Entire that holds an intent, the branches of the work, the sessions and the findings of the review agents. The rules of the project use none of this. The only instruction that names Entire is the check for live sessions, and the findings of the review agents stay open with no reader. The Project shows no issue at In progress while four lanes work, because the step that sets the value is a step by hand.

The file `explore.md` of this change holds the facts, the choices of the owner and the options that were not chosen. It also holds the choices for trail checks in the tracking audit and for an automation of the status. The owner took both out of this change on 2027-01-01, after the plan review, because the owner expects a move of the tracking from GitHub to beads. Issue #1253 holds the exploration of that move.

## What Changes

- One trail tracks the work on one issue while the work runs. When the work starts, the lane makes the trail, and the first line of its intent names the work item: `Issue: #<number>`. The lane links each later branch of the issue to the same trail. The issue and the Project keep the backlog and the order.
- The pull request of a change is a draft while the lane builds. After the tests, the implementation review and the suite review pass, and no finding of Medium or higher is open on the trail, the lane marks the pull request ready with `entire trail ready`. Then `ci-ok` must pass, and the label `review-ready` starts CodeRabbit as today.
- The findings of the review agents of Entire become a required step. The lane fixes a finding and resolves it, or it dismisses the finding with a reason after the owner agrees. The lane handles a finding of Low alone.
- Two custom review agents of Entire join the two presets: one for the rules of the project, and one for the risk of a change to stored data, callers, scopes, keys and secrets. A push starts each one for a pull request that changes one of the paths of the agent. The text that each agent follows is a file of the repository.
- A comparison of the findings of Entire with the findings of CodeRabbit runs for five pull requests that implement a change. One issue with the label `kind:decision` collects the counts. Then the owner decides about CodeRabbit.
- The gates of Entire are on as a report of what is ready. GitHub still merges, under the checks `ci-ok` and `merge-gate`. The owner arms the auto-merge of GitHub or merges by hand, and an agent does neither.
- At the start of a task, a lane reads the intents of the running sessions with `entire session intents`. The check for live streams stays as it is.
- A new Contributing page, "Entire", holds these rules. The pages "Review and merge" and "OpenSpec and the GitHub Project" change with it, and a new decision page records the choice. `AGENTS.md` and the apply guidance in `openspec/config.yaml` point to the new page.
- The GitHub tracking stays as it is: the issues, the Project, the step by hand that sets In progress, and the tracking audit.

### Choices that the owner will notice

- The first line of the intent of a trail is `Issue: #<number>`. It names the work item for a person who reads the list of the trails. No program reads it in this change.
- A draft pull request writes `Closes #<number>` from the start. If the Project sets In review for a draft, the board shows In review while the lane builds.
- The title of a trail is a conventional commit title, the same as the title of its pull request. Entire can use the name of the branch as the title of a draft pull request. The job `commits` of CI then fails until the lane corrects the title.
- The limit for findings is Medium. A pull request with an open finding of Medium or High does not get the label `review-ready`.
- If the fix of a finding brings a new finding of Medium or higher two times, the lane stops and asks the owner.
- A stale finding does not count. Entire marks a finding as stale after a push changes its code, and each push starts the agents again. One case differs. If the lane started a custom agent by hand for a pull request outside the paths of the agent, the lane resolves or dismisses each open finding of that agent from Medium, also a stale one.
- The rule about findings holds for each pull request that an agent works on, but not for a pull request of Renovate. Each of the two custom agents runs for a pull request that changes one of its paths. For any other pull request it runs only if the owner asks.
- With the billing of the organization on, each run of a review agent spends credit, a run of a preset too. On 2027-01-01 one run of a preset cost about 0.20 USD, and one run of a custom agent cost less than 0.10 USD. A push starts an agent only for a change to one of its paths. The presets have the paths of the code, so a pull request with only pages, OpenSpec files or change notes starts no preset. The owner chooses the model and the budget of a custom agent. If the owner asks for a run outside the paths, a lane starts it with `entire trail rerun-review --agent <id>`.
- At a limit of the review agents, the lane tells the owner. Nobody turns on a paid agent without the owner.
- The gates report only: findings from Medium, and the check `ci-ok`. The gate for an up to date branch and the human review gate are off. No gate stops a merge on GitHub.
- An agent also runs for a branch of Renovate that changes one of its paths, because the push trigger of an agent can only include branches.
- A new file `REVIEW.md` of the root tells a review agent to skip the paths that CodeRabbit skips. It points to the table of the review page, so the list keeps one place.
- An intent, a title and a finding hold nothing private, because nothing shows who can read a trail besides a person with a login of Entire.
- CI does not change. It runs for a draft as for a ready pull request, so a lane pushes a finished unit of work, and not each small step.

### Untested items

- Nothing shows who can read the trails of this project. The rule about private text is the guard.
- Nothing shows how long the two presets stay free.
- Nothing shows whether the workflow of the Project that sets In review for a linked pull request also acts on a draft. A task reads the status of the issue of this change after its draft opens, and the page states the result.

### Not in this change

- A check that compares the trails with the tracking, such as an issue in work that no trail names. Issue #1253 owns it, so that it is built one time, against the later tracking.
- An automation that sets the status of an issue from the events of a pull request. Issue #1253 owns what sets each status.
- A check of the gates of Entire before a merge. It belongs to the app that posts the status `merge-gate`, which is not in this repository.
- A plugin of Entire.
- The fields of a handoff record that name a trail and a session. The skills that write and read a handoff are in another repository.
- A test of the command `entire review` with its verdict on the trail. It is a spike of its own.
- A change to CI, to the git hooks or to the settings of CodeRabbit.

The tasks of this change open four issues: one for the third item, one for the sixth item, one for the comparison with CodeRabbit, and one that asks to read the use of the CI runners again after a month. For the fifth item, the tasks give the owner the text of a request for the other repository.

### Where the change differs from the convention

- A project usually keeps the state of a piece of work in one tracker. Here the trail holds the running work and the issue holds the backlog, because a trail has no milestone, no label and no order.
- A gate of Entire usually stops a merge. Here it is a report, because Entire cannot merge a repository that it mirrors from GitHub.
- A review agent usually gets its instructions in the settings of the review service. Here each custom agent reads its text from the checkout, and that text points to the pages, so that a rule has one place.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the apply guidance also names the page for Entire.

## Impact

- `openspec/config.yaml`: the apply guidance.
- `AGENTS.md`: one pointer to the new page. The block that `entire stream init-agents` writes does not change.
- `docs/src/content/docs/contributing/`: the new page `entire.md`, and the pages `review.md` and `openspec.md`. Two sentences of the page `build.md` change, because a pull request is now a draft from the start.
- `CONTRIBUTING.md`: the list of the pages names the new page.
- `docs/src/content/docs/decisions/`: a new page for the decision.
- `.agents/review/`: the two texts of the custom agents.
- `REVIEW.md`: a new file with one pointer for a review agent.
- The settings of Entire for the project, which only the owner can change: the two custom agents, the paths of the presets and the gates.
- No Rust code, no stored data and no dependency changes. No user of `mu` can see the change, so it needs no change note.
