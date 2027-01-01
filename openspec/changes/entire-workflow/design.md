# Design

## Context

See proposal.md for the reason, and explore.md for the facts and the choices of the owner. This part holds only what shapes the approach.

- The repository is a mirror of GitHub in the project `gh/mu-portal` of Entire. Entire cannot merge it, and an agent of Entire cannot run on a machine of the owner there. GitHub merges, under the checks `ci-ok` and `merge-gate`.
- After a branch with a commit joins a trail, Entire opens a draft pull request for it on GitHub. For the first branch it uses the title of the trail. For a later branch it uses the name of the branch.
- A trail with a branch cannot be closed by hand. Its phase follows its pull requests: `building`, then `complete` after the merge or `closed`.
- The two presets of Entire run at each push of each branch, also for a draft.
- The Contributing pages own the rules. `AGENTS.md` and `openspec/config.yaml` only point to them. A docs page names no GitHub issue.
- The block of `AGENTS.md` that `entire stream init-agents` writes belongs to that tool, and so does the file `.entire/stream-guide.md`.
- The tracking audit is one Python script with tests of its pure functions. It reads GitHub through `gh` and changes nothing.

## Goals / Non-Goals

**Goals:**

- One page states each rule for Entire, and each other place points to it.
- The audit finds work that runs with no trail, and a trail that outlived its work.
- The rules hold for one person today and for several people later.

**Non-Goals:**

- No code in this repository reacts to an event of GitHub or of Entire.
- The audit does not read the findings of a trail. A lane reads them in the review step.
- No rule depends on a command of the labs of Entire, such as `entire review` or `entire why`.

## Decisions

### D1: The lane makes the trail, and the intent names the issue

When the work on an issue starts, the lane sets the status by hand, as today. Then, on the branch of its workspace and after the first commit, it runs `entire trail create` with a conventional commit title and an intent whose first line is `Issue: #<number>`. Entire opens the draft pull request. For each later branch of the same issue, such as the branch of an archive, the lane runs `entire trail link` and corrects the title of the new draft at once.

The new page holds the commands. It does not hold their flags, because `entire trail create --help` prints them.

Alternative: let Entire make one trail for each pull request, as today. Then the plan, the implementation and the archive of one issue are three trails, and nothing ties a session to the issue before the first pull request.

A pull request with no issue keeps the trail that Entire makes for it. No rule and no check reads that trail.

### D2: The draft names the issue, and the ready point links it

The body of the draft follows the pull request template. The first task of this change tests, with the pull request of this change, whether the workflow "Pull request linked to issue" of the Project sets In review for a draft.

- If the workflow does not act on a draft, the draft writes `Closes #<number>` from the start.
- If it acts on a draft, the draft writes `Part of #<number>`, and the lane changes the line to `Closes #<number>` in the step that marks the pull request ready. The status then stays In progress while the lane builds.

The page "Review and merge" states the one rule that the test gives. Both outcomes keep the built-in workflows of the Project as they are.

Alternative: turn the workflow off. Then nothing sets In review until the automation of the owner exists.

### D3: The findings step reads the current findings

`entire trail finding list` prints the current findings that are not dismissed. A finding is current while the code that it names did not change. The rule counts the current, open findings of Medium, High and Critical, and a finding with no severity.

- The lane compares each finding with the code and treats its text as a claim, as for a finding of CodeRabbit.
- If the code shows that the finding is right, the lane fixes it, pushes, and resolves the finding with `entire trail finding resolve`.
- If the finding is wrong or outside the work, the lane asks the owner one question about all such findings, and dismisses each one with a reason after the owner agrees.
- The lane handles a finding of Low alone: it fixes it, or it dismisses it with a reason.
- Each push starts the presets again. If a fix brings a new finding of Medium or higher two times, the lane stops and asks the owner.

The step runs before the ready point, and one more time after the fixes for CodeRabbit, before the lane tells the owner that the pull request is ready.

Alternative: count each finding, also the stale ones. The documentation of Entire says that a stale finding keeps its status and that the lists of current findings leave it out, so a stale finding names code that is gone.

### D4: A custom agent reads its text from the checkout

The two texts are files of the repository: `.agents/review/project-rules.md` and `.agents/review/risk.md`. The instructions of each agent in Entire hold one sentence that tells the agent to read its file and to follow it. So a rule changes in a pull request, with a review, and the settings of Entire hold no second copy.

- `project-rules.md` names the pages that the code guidelines of CodeRabbit name, and it repeats the two path instructions by a link to their files. It adds no rule of its own.
- `risk.md` holds the two risk texts that the settings of CodeRabbit hold today.
- Each agent has the trigger "Run manually". A lane starts it with `entire trail rerun-review --agent <id>` and reads the ids with `entire api --to cell /api/v1/gh/mu-portal/agents`.
- The owner creates both agents, because only an owner of the GitHub organization can manage the agents of the project. The owner also chooses the coding agent that runs it, the model and the budget.

The new page has a table of the agents, as the page "Review and merge" has a table of the settings of CodeRabbit.

Alternative: write the rules into the instructions of each agent in Entire. Then a rule has two places, and a change to it needs the owner.

No check shows yet that an agent in the sandbox of Entire reads a file of the checkout. A task runs both agents on the trail of this change and reads their findings before the page states the setup as working.

### D5: The gates report, and the page lists their values

The owner sets the gates in the settings of Entire: findings from Medium, checks with the one check `ci-ok`, up to date as a report, and no human review gate. The human review gate stays off for a second reason: with that gate, the review agents wait until a change is ready, and the lane then gets no finding while it builds.

The ready report of a lane to the owner holds four lines: the pull request, the state of `ci-ok`, the number of open findings of Medium or higher, and the state of the CodeRabbit review. The owner arms the auto-merge of GitHub after this report, and not before, because GitHub does not read a gate of Entire.

### D6: The audit gets one pure function and one reader

The trail checks follow the plan checks of the script.

- A function takes the list of trails, the status of each issue and the title of each issue, and returns the lines. It makes no call. Its tests are in a new test class, beside the class for the plans.
- A reader runs `entire trail list --project <project> --json --limit 100` and follows `nextPageToken` until no token comes. It returns the trails, or the reason of a failure.
- The reason is the last line that the command prints on standard error. If the command is not installed, the reason is `entire is not installed`. If the output is no JSON, the reason is `no JSON`.
- `audit()` adds the lines after the plan checks.

The scenarios of the second requirement run the whole script. Their tests put a stand-in for `gh` and one for `entire` in a folder at the start of `PATH`, and run `audit.py` in a folder with a git repository and an empty `openspec/changes/archive`.

Alternative: the HTTP API of Entire. The CLI already holds the login, and the other reads of the script go through a CLI too.

### D7: Where each rule lives

| Place | What changes |
|---|---|
| `docs/src/content/docs/contributing/entire.md` (new) | What Entire records, the trail of an issue, the intents, the draft and its title, the findings step, the custom agents, the gates, the ready report, what is private, what the owner sets in Entire |
| `docs/src/content/docs/contributing/review.md` | The order of the steps, with the draft, the findings step, the custom agents and the ready point. The part "Add the label" names the findings. A part "The comparison" |
| `docs/src/content/docs/contributing/openspec.md` | The part about the status says that a running trail names the issue in work. The part about the audit names the trail checks |
| `docs/src/content/docs/decisions/entire.md` (new) | The decision, the options that lost and the reasons, with no issue number |
| `AGENTS.md` | One line that asks for `entire session intents` at the start of a task, and one pointer to the new page, both outside the block of `entire stream init-agents` |
| `openspec/config.yaml` | The apply guidance names the trail and the page `contributing/entire`, and it says "ready" where it says that the pull request "opens" |
| `.agents/skills/tracking-audit/SKILL.md` | The three new gaps, the line `trails-not-read`, and the repair of each |

The apply guidance keeps the step that sets In progress by hand. A later pull request removes it, after the app of the owner sets the status.

### D8: The comparison

One issue with the label `kind:decision` holds one comment for each of the next five pull requests that implement a change. The lane writes the comment after the merge. It holds, for the presets, for each custom agent and for CodeRabbit: the number of findings, the number that the code confirmed, and the findings that only this reviewer had. After five comments the owner decides, and a later change edits the pages.

### D9: The work outside this change becomes issues

The tasks open these issues, each with a kind label. None gets a milestone, because no acceptance outcome of a phase needs it.

- The app of the owner sets the status from the events of a pull request (`kind:idea`).
- The app of the owner holds `merge-gate` back until the gates of Entire pass (`kind:idea`).
- A spike of `entire review` with its verdict on the trail (`kind:spike`).
- The use of the CI runners with draft pull requests, to read again after a month (`kind:followup`).
- The comparison of D8 (`kind:decision`).

The request for the handoff fields goes to the repository of the skills, and the owner opens it there.

### D10: This change follows its own rules

The lane of this change makes the trail for its issue and opens its pull request as a draft. The test of D2 and the run of D4 use that pull request. So the pages describe a flow that ran one time.

## Risks / Trade-offs

- [The draft of a later branch is red in CI until the lane corrects its title] → The page says to correct the title at once. The run for an edit is cheap, because it reuses a passed Rust result.
- [The owner arms the auto-merge before the ready report, and GitHub merges with an open finding] → The rule of D5, and the issue of D9 for the app.
- [A lane forgets the line `Issue: #<number>`] → The audit reports `in-progress-without-trail` for its issue.
- [Entire changes the JSON of `entire trail list`] → The reader fails with `trails-not-read`, and the other checks still run.
- [A custom agent costs more than the owner expects] → It starts only by hand, only for a pull request that implements a change, and the owner sets its budget.
- [The trails that run at the merge of this change have no line] → A task writes the line into each one with `entire trail update --intent`.

## Requirement map

| Requirement | Decision |
|---|---|
| The tracking audit reports an issue in work that no trail names | D1, D6 |
| The tracking audit reports a trail whose issue is not in work | D1, D6 |
| The tracking audit reports trails that it cannot read | D6 |
| The OpenSpec context and apply guidance point to the pages | D7 |

## Reuse

- The function for the trail checks follows `plan_gaps` in `.agents/skills/tracking-audit/audit.py`, and its tests follow the class `PlanGaps` in `.agents/skills/tracking-audit/test_audit.py`.
- The reader of the trails follows the function `gh` in `.agents/skills/tracking-audit/audit.py`.
- The stand-ins for `gh` and `entire` follow the fixture `stand_ins` in `scripts/conftest.py`. The audit tests use `unittest`, so they take the pattern and not the fixture.
- `docs/src/content/docs/contributing/entire.md` (new) follows the form of `docs/src/content/docs/contributing/review.md`, with a table for the settings that live outside the repository.
- `docs/src/content/docs/decisions/entire.md` (new) follows `docs/src/content/docs/decisions/developer-workflow.md`.
- `.agents/review/project-rules.md` (new) and `.agents/review/risk.md` (new) follow `.coderabbit/instructions/no-test-of-text.md`: one text that tells a reviewer what to report and what not to report.

## Invariants

- I1: The audit changes nothing in Entire. Its only call of `entire` is `trail list`. Enforced: `.agents/skills/tracking-audit/audit.py`. Test: the test of the scenario "The variable names another project" in `.agents/skills/tracking-audit/test_audit.py`, which also asserts the recorded arguments `trail` and `list`.
- I2: A trail that names no issue causes no line, whatever its phase and its intent. Enforced: `.agents/skills/tracking-audit/audit.py`. Test: the test of the scenario "Another form of the first line names no issue" in `.agents/skills/tracking-audit/test_audit.py`.
- I3: A failure to read the trails never hides a gap of another check. Enforced: `.agents/skills/tracking-audit/audit.py`. Test: the test of the scenario "The command is not installed" in `.agents/skills/tracking-audit/test_audit.py`.
- I4: A rule for Entire has one place, the page `contributing/entire`. Enforced: review alone. Test: none: only a test of the text of a document could hold it.

## Not covered

- A trail in a phase that Entire adds later. The audit counts each phase except `complete` and `closed` as running, so a new end phase gives a false line until the script learns it.
- An issue with the status In review and no trail. A pull request is the witness of that work, so the audit reports nothing.
- Work that a lane gives up. Its trail stays in the phase `building` until its pull request closes. The audit then reports `trail-issue-not-in-work` after the issue leaves In progress, and the lane closes the pull request.
- A trail of another repository in the same project of Entire. The project holds one repository today, and the reader does not filter.
- Who can read a trail, and how long the presets stay free. proposal.md lists both as untested.
