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
- The audit finds work that runs with no trail, and a trail whose issue waits.
- The rules hold for one person today and for several people later.

**Non-Goals:**

- No code in this repository reacts to an event of GitHub or of Entire.
- The audit does not read the findings of a trail. A lane reads them in the review step.
- No rule depends on a command of the labs of Entire, such as `entire review` or `entire why`.

## Decisions

### D1: The lane makes the trail, and the intent names the issue

When the work on an issue starts, the lane sets the status by hand, as today. Then, on the branch of its workspace and after the first commit, it runs `entire trail create` with a conventional commit title and an intent whose first line is `Issue: #<number>`. Entire opens the draft pull request. For each later branch of the same issue, such as the branch of an archive, the lane runs `entire trail link` and corrects the title of the new draft at once.

The branch of an archive joins the trail after its issue is Done, and the trail then runs again. So a running trail that names a Done issue is no gap for the audit.

The new page holds the commands. It does not hold their flags, because `entire trail create --help` prints them.

Alternative: let Entire make one trail for each pull request, as today. Then the implementation and the archive of one issue are two trails, and nothing ties a session to the issue before the first pull request.

A pull request with no issue keeps the trail that Entire makes for it. No rule and no check reads that trail.

### D2: The draft names the issue, and the ready point links it

The body of the draft follows the pull request template. The first tasks of this change test, with the pull request of this change, whether the workflow "Pull request linked to issue" of the Project sets In review for a draft.

- If the workflow does not act on a draft, the draft writes `Closes #<number>` from the start, and no other text about that line changes.
- If it acts on a draft, the draft writes `Part of #<number>`, and the lane changes the line to `Closes #<number>` in the step that marks the pull request ready. The status then stays In progress while the lane builds.

The rule has one place: the paragraph about the line of the body on the page `contributing/openspec`. The page "Review and merge" links to it. For the second outcome, three more texts say today that a pull request writes `Closes`, and each one changes so that it agrees: the apply guidance of `openspec/config.yaml`, the part "Tracking duties" of `AGENTS.md`, and the comment of `.github/pull_request_template.md`.

Both outcomes keep the built-in workflows of the Project as they are.

Alternative: turn the workflow off. Then nothing sets In review until the automation of the owner exists.

### D3: The findings step adds only what differs for Entire

The part "Handle the findings" of the page "Review and merge" already says how a lane treats a finding: compare it with the code, treat its text as a claim, fix what the code shows to be right, and ask the owner one question about the rest. The findings step of Entire links to that part and adds only these points:

- The limit. The rule counts the open findings of Medium, High and Critical, and a finding with no severity. The lane handles a finding of Low alone: it fixes it, or it dismisses it with a reason.
- The commands. After the fix is pushed, the lane resolves the finding with `entire trail finding resolve`. After the owner agrees that a finding is wrong or outside the work, the lane dismisses it with a reason.
- The presets and stale findings. Each push starts the presets again, and Entire marks a finding as stale after a push changes its code. For a finding of a preset, the rule counts only the current ones, which `entire trail finding list` prints.
- The custom agents and stale findings. No push starts a custom agent again, so nothing reads the new code for it. The lane resolves or dismisses each open finding of a custom agent from Medium, also a stale one, which `entire trail finding list --freshness any` prints.
- The stop. If a fix brings a new finding of Medium or higher two times, the lane stops and asks the owner.

The step runs before the ready point, and one more time after the fixes for CodeRabbit, before the lane tells the owner that the pull request is ready.

Alternative: count each stale finding, also of a preset. The documentation of Entire says that a stale finding keeps its status and that the lists of current findings leave it out. A preset reads each new commit, so a stale finding of a preset names code that is gone.

### D4: A custom agent reads its text from the checkout

The two texts are files of the repository: `.agents/review/project-rules.md` and `.agents/review/risk.md`. The instructions of each agent in Entire hold one sentence that tells the agent to read its file and to follow it. So a change to what an agent reports goes through a pull request, and the settings of Entire hold no copy.

Neither file lists a rule or a page of rules, because the page "Review and merge" already holds both lists:

- `project-rules.md` tells the agent to read the table "Code guidelines" of that page and to apply each page of the table to its files, and to read the two texts that the table "Path instructions" names. It states only what a finding must hold.
- `risk.md` tells the agent to read the part "Risk instructions" of that page and the decision pages that the part names, and to report a change that the part calls a high risk. It copies neither risk text.
- Each agent has the trigger "Run manually". A lane starts it with `entire trail rerun-review --agent <id>` and reads the ids with `entire api --to cell /api/v1/gh/mu-portal/agents`.
- The owner creates both agents, because only an owner of the GitHub organization can manage the agents of the project. The owner also chooses the coding agent that runs it, the model and the budget.

The new page has a table of the agents, as the page "Review and merge" has a table of the settings of CodeRabbit.

Alternative: write the rules into the instructions of each agent in Entire, or into the two files. Then a rule has one more place, and a new page of rules misses the agent.

No check shows yet that an agent in the sandbox of Entire reads a file of the checkout. A task runs both agents on the trail of this change and reads their findings before the page states the setup as working.

### D5: The gates report, and the page lists their values

The owner sets the gates in the settings of Entire: findings from Medium, checks with the one check `ci-ok`, up to date as a report, and no human review gate. The human review gate stays off for a second reason: with that gate, the review agents wait until a change is ready, and the lane then gets no finding while it builds.

The ready report of a lane to the owner holds four lines: the pull request, the state of `ci-ok`, the number of open findings of Medium or higher, and the state of the CodeRabbit review. The owner arms the auto-merge of GitHub after this report, and not before, because GitHub does not read a gate of Entire.

### D6: The audit gets one pure function and one reader

The trail lines follow the plan lines of the script.

- A function takes the list of trails, the status of each issue and the title of each issue, and returns the lines. It makes no call. Its tests are in a new test class, beside the class for the plans.
- The intent of a trail is the field `body` of the JSON. An intent that is empty or null names no issue.
- A reader runs `entire trail list --project <project> --json --limit 100`, and it adds `--page-token <token>` while an answer holds a `nextPageToken`. It returns the trails, or the reason of a failure. It makes no other call of `entire`.
- The reason of a failed command is the last line that the command prints on standard error. If standard error is empty, the reason is `exit status <number>`. If the command is not installed, the reason is `entire is not installed`. If the output is no JSON, the reason is `no JSON`. If the JSON holds no list `items`, or an item lacks `number`, `phase` or `body`, the reason is `unknown JSON`.
- `audit()` reads the trails after the plan lines, and it goes on to the change folders after a failed read.

The scenarios that run the whole script use stand-ins for `gh` and `entire`. Their tests set `PATH` to the folder of the stand-ins, `/usr/bin` and `/bin`, so that a machine with Entire cannot answer for a stand-in that is absent. They start `audit.py` with the running Python, and not through `uv`, in a folder with a git repository and an `openspec/changes/archive` folder. The stand-in for `entire` writes one line for each call, so a test can assert the whole list of calls.

Alternative: the HTTP API of Entire. The CLI already holds the login, and the other reads of the script go through a CLI too.

### D7: Where each rule lives

| Place | What changes |
|---|---|
| `docs/src/content/docs/contributing/entire.md` (new) | What Entire records, the trail of an issue, the intents of the running sessions and the command that reads them, the draft and its title, the findings step of D3 with a link to the part "Handle the findings", the custom agents, the gates, the ready report, what is private, what the owner sets in Entire |
| `docs/src/content/docs/contributing/review.md` | The order of the steps, with the draft, the findings step, the custom agents and the ready point. The part "Add the label" names the findings. A part "The comparison" |
| `docs/src/content/docs/contributing/openspec.md` | The part about the status says that a running trail names the issue in work. The paragraph about the line of the body holds the rule of D2. The part about the audit names the trail lines |
| `docs/src/content/docs/decisions/entire.md` (new) | The decision, the options that lost and the reasons, with no issue number |
| `AGENTS.md` | One pointer, outside the block of `entire stream init-agents`, that tells an agent to read the page `contributing/entire` at the start of a task. It states no rule of that page |
| `openspec/config.yaml` | The apply guidance names the trail and the page `contributing/entire`, and it says "ready" where it says that the pull request "opens" |
| `.agents/skills/tracking-audit/SKILL.md` | The three new gaps, the line `trails-not-read`, and the repair of each |

The apply guidance keeps the step that sets In progress by hand. A later pull request removes it, after the app of the owner sets the status.

### D8: The comparison

One issue with the label `kind:decision` holds one comment for each of the next five pull requests that implement a change. The lane writes the comment after the merge. It holds, for the presets, for each custom agent and for CodeRabbit: the number of findings, the number that the code showed to be right, and the findings that only this reviewer had. After five comments the owner decides, and a later change edits the pages. The part "The comparison" of the page "Review and merge" states what a comment holds, which pull requests count, and who decides.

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
- [Entire changes the JSON of `entire trail list`] → The reader fails with `trails-not-read unknown JSON`, and the other lines still come.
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

- The function for the trail lines follows `plan_gaps` in `.agents/skills/tracking-audit/audit.py`, and its tests follow the class `PlanGaps` in `.agents/skills/tracking-audit/test_audit.py`.
- The reader of the trails follows the function `gh` in `.agents/skills/tracking-audit/audit.py`.
- The stand-ins for `gh` and `entire` follow the class `StandIns` in `scripts/conftest.py`: a folder of small programs that replaces `PATH`, and a record of each call. The audit tests use `unittest`, so they take the pattern and not the fixture.
- `docs/src/content/docs/contributing/entire.md` (new) follows the form of `docs/src/content/docs/contributing/review.md`, with a table for the settings that live outside the repository.
- `docs/src/content/docs/decisions/entire.md` (new) follows `docs/src/content/docs/decisions/developer-workflow.md`.
- `.agents/review/project-rules.md` (new) and `.agents/review/risk.md` (new) follow `.coderabbit/instructions/no-test-of-text.md`: one text that tells a reviewer what to report and what not to report.

## Invariants

- I1: The audit changes nothing in Entire. Each call of `entire` starts with `trail list`. Enforced: `.agents/skills/tracking-audit/audit.py`. Test: `test_the_variable_names_the_project` in `.agents/skills/tracking-audit/test_audit.py`, which asserts that the whole list of recorded calls is one call that starts with `trail list`.
- I2: A trail that names no issue causes no line, whatever its phase and its intent. Enforced: `.agents/skills/tracking-audit/audit.py`. Test: `test_an_intent_without_the_first_line_names_no_issue` in `.agents/skills/tracking-audit/test_audit.py`, with an empty intent, a null intent and an intent whose second line is `Issue: #746`.
- I3: A failure to read the trails never hides a gap of another check, before or after the read. Enforced: `.agents/skills/tracking-audit/audit.py`. Test: `test_a_missing_command_keeps_the_other_gaps` in `.agents/skills/tracking-audit/test_audit.py`, which asserts a gap of the issues and a gap of the change folders.
- I4: A rule for Entire has one place, the page `contributing/entire` or a page that it links to. Enforced: review alone. Test: none: only a test of the text of a document could hold it.

## Not covered

- A trail in a phase that Entire adds later. The audit counts each phase except `complete` and `closed` as running, so a new end phase gives a false line until the script learns it.
- An issue with the status In review and no trail. A pull request is the witness of that work, so the audit reports nothing.
- A trail that a lane leaves behind on a Done issue. The branch of an archive makes the same state, so the audit reports nothing.
- Work that a lane gives up. Its trail stays in the phase `building` until its pull request closes. The audit reports `trail-issue-not-in-work` after the issue goes back to Next or Parked, and the lane closes the pull request.
- A trail of another repository in the same project of Entire. The project holds one repository today, and the reader does not filter.
- Who can read a trail, and how long the presets stay free. proposal.md lists both as untested.
