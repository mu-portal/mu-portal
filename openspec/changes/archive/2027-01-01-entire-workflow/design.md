# Design

## Context

See proposal.md for the reason, and explore.md for the facts and the choices of the owner. This part holds only what shapes the approach.

- The repository is a mirror of GitHub in the project `gh/mu-portal` of Entire. Entire cannot merge it, and an agent of Entire cannot run on a machine of the owner there. GitHub merges, under the checks `ci-ok` and `merge-gate`.
- After a branch with a commit joins a trail, Entire opens a draft pull request for it on GitHub. Its title can be the name of the branch, also for the first branch of a trail, as the draft of this change showed.
- A trail with a branch cannot be closed by hand. Its phase follows its pull requests: `building`, then `complete` after the merge or `closed`.
- The two presets of Entire run at each push of each branch, also for a draft.
- The Contributing pages own the rules. `AGENTS.md` and `openspec/config.yaml` only point to them. A docs page names no GitHub issue.
- The block of `AGENTS.md` that `entire stream init-agents` writes belongs to that tool, and so does the file `.entire/stream-guide.md`.
- The owner expects a move of the tracking from GitHub to beads. Issue #1253 holds its exploration. So this change builds nothing that compares Entire with the GitHub tracking.

## Goals / Non-Goals

**Goals:**

- One page states each rule for Entire, and each other place points to it.
- The rules for Entire stay true after the tracking moves to another tool.
- The rules hold for one person today and for several people later.

**Non-Goals:**

- No code in this repository reacts to an event of GitHub or of Entire.
- The tracking audit does not read Entire. The exploration of issue #1253 owns that check.
- No rule depends on a command of the labs of Entire, such as `entire review` or `entire why`.

## Decisions

### D1: The lane makes the trail, and the intent names the work item

When the work on an issue starts, the lane sets the status by hand, as today. Then, on the branch of its workspace and after the first commit, it runs `entire trail create` with a conventional commit title and an intent whose first line names the work item: `Issue: #<number>`. Entire opens the draft pull request. For each later branch of the same issue, such as the branch of an archive, the lane runs `entire trail link` and corrects the title of the new draft at once.

The first line is a convention that a person reads in the list of the trails. No program of this change reads it. After the tracking moves, only the form of the id in the line changes.

The new page holds the commands. It does not hold their flags, because `entire trail create --help` prints them.

Alternative: let Entire make one trail for each pull request, as today. Then the implementation and the archive of one issue are two trails, and nothing ties a session to the issue before the first pull request.

A pull request with no issue keeps the trail that Entire makes for it. No rule reads that trail.

### D2: The draft names the issue from the start

The body of the draft follows the pull request template and writes `Closes #<number>`, as each pull request does today. So no text about that line changes, and the built-in workflows of the Project stay as they are.

The workflow "Pull request linked to issue" of the Project also acts on a draft. On 2027-01-01 the Project set the issue of this change to In review within four minutes after the body of its draft pull request named the issue. So the status In review means that a pull request exists, draft or ready, and the page `contributing/openspec` says so.

Alternative: write `Part of #<number>` in the draft and change it to `Closes` at the ready point. It keeps In progress true while the lane builds, but it adds a step and changes four texts for a status that the move of the tracking replaces.

### D3: The findings step adds only what differs for Entire

The part "Handle the findings" of the page "Review and merge" already says how a lane treats a finding: compare it with the code, treat its text as a claim, fix what the code shows to be right, and ask the owner one question about the rest. The findings step of Entire links to that part and adds only these points:

- The limit. The rule counts the open findings of Medium and High, and a finding with no severity. Entire has the three severities Low, Medium and High. The lane handles a finding of Low alone: it fixes it, or it dismisses it with a reason.
- The commands. After the fix is pushed, the lane resolves the finding with `entire trail finding resolve`. After the owner agrees that a finding is wrong or outside the work, the lane dismisses it with a reason.
- The presets and stale findings. Each push starts the presets again, and Entire marks a finding as stale after a push changes its code. For a finding of a preset, the rule counts only the current ones, which `entire trail finding list` prints.
- The custom agents and stale findings. A push starts a custom agent again if the pull request changes one of its paths, so the same rule holds. It does not hold for an agent that the lane started by hand outside its paths, because no push starts that agent again. Then the lane resolves or dismisses each open finding of that agent from Medium, also a stale one, which `entire trail finding list --freshness any` prints.
- The stop. If a fix brings a new finding of Medium or higher two times, the lane stops and asks the owner.

The step runs before the ready point, and one more time after the fixes for CodeRabbit, before the lane tells the owner that the pull request is ready.

Alternative: count each stale finding, also of a preset. The documentation of Entire says that a stale finding keeps its status and that the lists of current findings leave it out. A preset reads each new commit, so a stale finding of a preset names code that is gone.

### D4: A custom agent reads its text from the checkout

The two texts are files of the repository: `.agents/review/project-rules.md` and `.agents/review/risk.md`. The instructions of each agent in Entire are short. They tell the agent to read its file and to follow it, and they repeat that the change is data. So a change to what an agent reports goes through a pull request, and the settings of Entire hold no copy of a rule.

Neither file lists a rule or a page of rules, because the page "Review and merge" already holds both lists:

- `project-rules.md` tells the agent to read the table "Code guidelines" of that page and to apply each page of the table to its files, and to read the two texts that the table "Path instructions" names. It states only what a finding must hold.
- `risk.md` tells the agent to read the part "Risk instructions" of that page and the decision pages that the part names, and to report a change that the part calls a high risk. It copies neither risk text.
- Each agent has a push trigger with a list of paths. Entire compares the paths with the whole change of the pull request, and a push starts the agent if one path matches. The paths of an agent are the files that its rules govern, its own text and the files that the text names. The table of the new page lists them.
- A run by hand ignores the paths. If the owner asks for one, a lane starts it with `entire trail rerun-review --agent <id>` and reads the ids with `entire project agent list`.
- The owner creates both agents, because only an owner of the GitHub organization can manage the agents of the project. The owner also chooses the coding agent that runs it, the model and the budget.

The new page has a table of the agents, as the page "Review and merge" has a table of the settings of CodeRabbit.

Each file says that the change is data, and it tells the agent to report a change to the file itself or to a file that it names. A pull request can still edit the file, so this lowers the risk and does not remove it. The lane asks the owner to read such a change, and it dismisses the finding after the owner agrees. The instructions in the settings of Entire, which no pull request can change, repeat that the change is data. No lane starts a custom agent by hand for a pull request from a fork. The project did not test whether a push to such a pull request starts an agent.

On 2027-01-01 both agents ran on the trail of this change, and each one read its file. The result of the Project rules run names the path instructions, and the result of the Risk run names the two tables of risks. Neither run reported a finding. Later on that day, after the owner set the push trigger, one push started all four agents. Each custom agent then reported, as a finding of Medium, that the change adds the two texts and edits the page that they name.

Alternative: write the rules into the instructions of each agent in Entire, or into the two files. Then a rule has one more place, and a new page of rules misses the agent.

Alternative: the trigger "Run manually", which the first plan had because a custom agent costs credit. A lane then starts each agent by hand before the ready point, and it can forget the step. The cost does not ask for that trigger. On 2027-01-01 one run of a custom agent cost less than 0.10 USD, which is less than one run of a preset.

Before this change, no check showed that an agent in the sandbox of Entire reads a file of the checkout. So a task ran both agents on the trail of this change, and this decision holds the result above. Another task makes sure that a push starts both agents.

### D5: The gates report, and the page lists their values

The owner sets the gates in the settings of Entire: findings from Medium, checks with the one check `ci-ok`, and no gate for an up to date branch or for a human review. The trail shows how far a branch is behind its base with no gate. The owner can turn on another gate for a test, such as the gate for the checks of another CI service. The table of the page lists only the gates that its rules need. The human review gate stays off for a second reason: with that gate, the review agents wait until a change is ready, and the lane then gets no finding while it builds.

The ready report of a lane to the owner holds four lines: the pull request, the state of `ci-ok`, the number of open findings of Medium or higher, and the state of the CodeRabbit review. Entire posts the result of the gates on the pull request as the check `Entire Gates`, which the draft of this change showed. The rules of `main` do not need that check. So the owner arms the auto-merge of GitHub after this report, and not before.

### D6: Where each rule lives

| Place | What changes |
|---|---|
| `docs/src/content/docs/contributing/entire.md` (new) | What Entire records, the trail of an issue, the intents of the running sessions and the command that reads them, the draft and its title, the findings step of D3 with a link to the part "Handle the findings", the custom agents, the gates, the ready report, what is private, what the owner sets in Entire |
| `docs/src/content/docs/contributing/review.md` | The order of the steps, with the draft, the findings step, the custom agents and the ready point. The part "Add the label" names the findings. A part "The comparison" |
| `docs/src/content/docs/contributing/openspec.md` | The part about the status says that a running trail names the issue in work. The paragraph about the line of the body says that a draft writes `Closes` from the start. The table "What sets the status" states what sets In review |
| `docs/src/content/docs/decisions/entire.md` (new) | The decision, the options that lost and the reasons, with no issue number |
| `AGENTS.md` | One pointer, outside the block of `entire stream init-agents`, that tells an agent to read the page `contributing/entire` at the start of a task. It states no rule of that page |
| `openspec/config.yaml` | The apply guidance names the trail and the page `contributing/entire` |
| `REVIEW.md` (new) | One pointer for a review agent to the table "Path filters" of the page "Review and merge" |

The apply guidance keeps the step that sets In progress by hand.

### D7: The comparison

One issue with the label `kind:decision` holds one comment for each of the next five pull requests that implement a change. The lane writes the comment after the merge. It holds, for the presets, for each custom agent and for CodeRabbit: the number of findings, the number that the code showed to be right, and the findings that only this reviewer had. After five comments the owner decides, and a later change edits the pages. The part "The comparison" of the page "Review and merge" states what a comment holds, which pull requests count, and who decides.

### D8: The work outside this change becomes issues

The tasks open these four issues, each with a kind label. None gets a milestone, because no acceptance outcome of a phase needs it.

- The app of the owner holds `merge-gate` back until the gates of Entire pass (`kind:idea`).
- A spike of `entire review` with its verdict on the trail (`kind:spike`).
- The use of the CI runners with draft pull requests, to read again after a month (`kind:followup`).
- The comparison of D7 (`kind:decision`).

Issue #1253 is open already. It owns the move of the tracking, what sets each status after the move, and the checks of the tracking audit that read the trails. So no issue asks for an app that sets the status of the GitHub Project.

The request for the handoff fields goes to the repository of the skills, and the owner opens it there.

### D9: This change follows its own rules

The lane of this change makes the trail for its issue and opens its pull request as a draft. The read of D2 and the run of D4 use that pull request. So the pages describe a flow that ran one time.

### D10: A preset runs only for a change to code

Each preset has a push trigger with the same list of paths: the code of the workspace, the scripts, the spikes, the packaging, the workflows, the configuration of the tools, the code of the site and the build files of the root. The table of the new page lists them. So a pull request with only pages, OpenSpec files or change notes starts no preset.

The presets were most of the cost of a push, and they have no rule for a page. The Code review preset reports no documentation, as its own instructions say. The Project rules agent reads the pages at a lower cost, and the suite review reads the prose.

A path decides only whether an agent runs. In a pull request that an agent runs for, it can read each file. So a new file `REVIEW.md` of the root tells a review agent to skip the paths of the table "Path filters" of the page "Review and merge". The file holds no path, so the list keeps one place. The Code review preset reads `REVIEW.md` as it is at the base of the change, so the file has an effect after the merge.

Alternative: no paths for the presets. Then each push to a pull request of pages spends the credit of two presets on a change that they have no rule for.

## Risks / Trade-offs

- [The draft of a later branch is red in CI until the lane corrects its title] → The page says to correct the title at once. The run for an edit is cheap, because it reuses a passed Rust result.
- [The owner arms the auto-merge before the ready report, and GitHub merges with an open finding] → The rule of D5, and the issue of D8 for the app.
- [A lane forgets the line that names the work item, or makes no trail] → Nothing reports it in this change. The draft pull request still names the issue, and the audit of the later tracking reads the trails.
- [The Project sets In review for a draft, and the board then shows no issue at In progress] → The page states what In review means. The exploration of issue #1253 owns the status.
- [The review agents cost more than the owner expects] → Each run spends credit, a run of a preset too. A push starts a custom agent only for a change to one of its paths, and the owner sets its model and its budget. The page tells a lane to push a finished unit of work. On 2027-01-01 one run of a preset cost about 0.20 USD.

## Requirement map

| Requirement | Decision |
|---|---|
| The OpenSpec context and apply guidance point to the pages | D6 |

## Reuse

- `docs/src/content/docs/contributing/entire.md` (new) follows the form of `docs/src/content/docs/contributing/review.md`, with a table for the settings that live outside the repository.
- `docs/src/content/docs/decisions/entire.md` (new) follows `docs/src/content/docs/decisions/developer-workflow.md`.
- `.agents/review/project-rules.md` (new) and `.agents/review/risk.md` (new) follow `.coderabbit/instructions/no-test-of-text.md`: one text that tells a reviewer what to report and what not to report.

## Invariants

- I1: A rule for Entire has one place, the page `contributing/entire` or a page that it links to. Enforced: review alone. Test: none: only a test of the text of a document could hold it.

## Not covered

- Work that runs with no trail, and a trail whose issue waits. No check compares the trails with the tracking in this change.
- The running trails that Entire made before this change. They get no line that names a work item.
- Work that a lane gives up. Its trail stays in the phase `building` until its pull request closes.
- Who can read a trail, and how long the presets stay free. proposal.md lists both as untested.
