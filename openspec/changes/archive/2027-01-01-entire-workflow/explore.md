---
name: entire-workflow
mode: full
status: adopted
recall: done
---
# Exploration: entire-workflow

## Problem

Question: Entire now records and shows the agent sessions of this repository. Which rules of the workflow and which instructions must change because of it?

Why: The owner wants Entire to do four jobs in this project: keep the record of each session, show what each running session works on, take part in the review, and hold work items. Three tooling pull requests added Entire, and they added no rule for these jobs. The owner and each agent session have the problem, because no instruction says what to do with a trail, a finding or a live session.

If nothing is done: The findings of the review agents of Entire stay unread. The trails stay open after their change merges, and they show a status that nobody keeps. The check for live sessions finds nothing, because no session streams. No agent uses the record of the sessions to answer a question.

- K1: The rules hold for one person with several sessions, and they do not break when other people join.
- K2: The repository is public. No transcript of a session and no private detail goes into it.
- K3: The Contributing pages own the rules. `AGENTS.md` and `openspec/config.yaml` point to a page and do not state a rule a second time.
- K4: A page under `docs/` names no GitHub issue, discussion, project or commit.
- K5: A file or a block that a tool writes and reads again keeps the form of the tool. This covers the stream guide in `AGENTS.md` and the skills that the OpenSpec CLI writes.
- K6: A function that Entire or another tool in use has is used before a new script is written.

## Parts

- The record of the sessions: when an agent reads it, and what stays private.
- The sessions that run at the same time: the controller, the lanes, and the rule that stops an agent.
- The review: the findings of the review agents of Entire, and their place beside the other reviews.
- The work items: what a trail holds, what the issue and the Project hold, and who ends a trail.
- The merge: the gates of a trail, and a merge by Entire that the owner armed.
- The handoff between sessions: the record in engram and the resume of Entire.
- The places of the rules: a Contributing page, `AGENTS.md`, `openspec/config.yaml`, the project skills, the template of the pull request and CI.

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | Entire is on for Claude Code, Codex, OpenCode and Pi. Each one has hooks of Entire in the repository. | `entire status --json`, `.claude/settings.json`, `.codex/hooks.json`, `.opencode/plugin/entire.ts`, `.pi/extensions/entire/index.ts` |
| F2 | A checkpoint holds the transcript of a session. The checkpoints go to a private repository, and a push sends them by itself. | `.entire/settings.json`, pull request 1204, `entire status --json` (`checkpoint_push_policy`) |
| F3 | `AGENTS.md` holds the guide of `entire stream`: an agent lists the live sessions at the start of a task and before an edit, and it stops if another session is related. No other file of instructions names Entire. | `AGENTS.md`, `.entire/stream-guide.md`, `rg -il entire` |
| F4 | No Contributing page names Entire. The pages own the rules of the project. | `rg -il entire docs/`, engram fz5gwkprd2 |
| F5 | No session streams now. `entire stream list --live --json` gives an empty list, but six sessions of the owner work in the repository. | `entire stream list --live --json`, `entire session intents` |
| F6 | `entire session intents` lists one line for each session that says what the session works toward. A hook asks each agent to keep this line current. | `entire session intents`, the text of the hook at each prompt |
| F7 | One session is the controller. It runs the other sessions as lanes, and its intent names the setup of Entire. So related sessions are the normal state here. | `entire session intents` |
| F8 | Entire holds 26 trails for this project. A trail is a work item with an intent, one change for each branch, findings, approvals and gates. Each pull request got a trail, also the ones of Renovate. | `entire trail list --project gh/mu-portal` |
| F9 | Each trail has the status `open`, also the 18 whose change merged. The status does not say whether the work ended. F43 gives the reason. | `entire trail list --project gh/mu-portal`, `entire trail show 18` |
| F10 | A trail has a phase (`building`, `complete`) and a review state (`draft`). The GitHub Project holds the status of the work by rule. So two places hold a status now. | `entire trail show 25`, `docs/src/content/docs/contributing/openspec.md` |
| F11 | The review agents of Entire read a pushed branch and write findings on its trail. Trail 20 has five open findings, four of the severity Medium. No rule says who reads them. | `entire trail finding list mu-portal/20`, `docs/src/content/docs/contributing/review.md` |
| F12 | The gates of a trail are approvals, checks, findings and up_to_date. Each one shows `skipped` on the trails that I read. | `entire trail show 20`, `entire trail show 25` |
| F13 | Entire can merge a change, and it can merge by itself when the gates pass. The page Review and merge says that the owner merges and that an agent never merges. | `entire agent-help trail merge`, `entire agent-help trail auto-merge`, `docs/src/content/docs/contributing/review.md` |
| F14 | Entire writes a link to the trail at the top of the body of each pull request. The template of the pull request does not know this block. | pull requests 1198, 1204 and 1226, `.github/pull_request_template.md` |
| F15 | Pull request 1226 merged with the empty line `Closes #` of the template. No issue tracks the adoption of Entire. | `gh pr view 1226`, `gh issue list --search entire` |
| F16 | Entire can answer why a line exists, and it can search the sessions, the checkpoints and the trails. No instruction tells an agent when to use this. | `entire agent-help why`, `entire agent-help search` |
| F17 | A session can go on from a branch or a trail with `entire session resume` and `entire trail resume`. The sessions of this repository hand work over with a record in engram, which the skills `wrap` and `pickup` write and read. | `entire agent-help session`, engram 7hkwb1mh8k |
| F18 | The rules of OpenSpec name the GitHub issue and the Project. They name no trail: not in the proposal, not in the guidance of apply, not in the guidance of archive. | `openspec/config.yaml` |
| F19 | The skill `tracking-audit` compares the Project, the labels, the milestones and the folders of OpenSpec. It does not read the trails. | `.agents/skills/tracking-audit/SKILL.md` |
| F20 | `agent-workspace close` can delete the log, the temporary files and the session copy of Entire with a worktree. | `.agent-workspace.toml` |
| F21 | A change of only the settings of Claude Code or of Entire starts the Rust job in CI. Issue 1206 tracks it. | `gh issue list --search entire` |
| F22 | The command `entire stream init-agents` writes the guide into `AGENTS.md` and `CLAUDE.md` again. So the part of `AGENTS.md` that it wrote belongs to the tool. | `.entire/stream-guide.md` |
| F23 | Engram holds no decision, no assumption and no record `not-building` about Entire. | `search_memory` in the scope of the repository, three queries |
| F24 | Entire merges a change by itself only in a repository that Entire hosts. It does not do this for a mirror of a GitHub repository, and this repository is such a mirror. | https://docs.entire.com/guides/trails/gates.md (part Auto-Merge), `entire status --json` |
| F25 | A change in a mirror uses its GitHub pull request for CI and for the merge. A review of Entire and a review of GitHub are separate, and the rules of the GitHub branch still hold after the gates of Entire pass. | https://docs.entire.com/guides/trails/overview.md |
| F26 | A move to the hosting of Entire stops the sync with GitHub. The GitHub repository stays, but Entire no longer follows it. | https://docs.entire.com/guides/repositories/repository.md |
| F27 | A review agent of Entire runs at a push to an open change that is ready for review. In a repository with no approvals gate, each open change counts as ready, so the agents run at each push. | https://docs.entire.com/guides/trails/agents.md |
| F28 | The presets Code review and Slop run with no payment, inside limits of fair use that Entire can change. Another agent costs credit. | https://docs.entire.com/billing.md |
| F29 | The findings gate blocks a merge by Entire for each open finding at or above a severity that the repository sets. A finding stays open over each push until somebody resolves or dismisses it. | https://docs.entire.com/guides/trails/gates.md |
| F30 | The checks gate of a mirror reads the checks that GitHub reports on the latest commit. It does not read the rules of the GitHub branch. | https://docs.entire.com/guides/ci/checks.md |
| F31 | A trail has the status `open` or `closed`. Its phase follows the linked work, and a trail with no branch is in the phase Planning. A trail also has a title, an intent, a type, a priority and assignees. It has no milestone, no label and no order among trails. | https://docs.entire.com/guides/trails/overview.md, `entire agent-help trail update` |
| F32 | A stream sends the transcript of a session to Entire while it runs. A person with write access to the repository can watch it. A stream uses only the built-in rules that remove secrets, not the rules of the repository. | https://docs.entire.com/guides/sessions/stream-sessions.md |
| F33 | The page of a trail asks for a login. Nothing that I read says whether each person with a login can read the trails of a public mirror. | `curl` of a trail page with no login gives a redirect to the login |
| F34 | The `main` branch needs the check `ci-ok` and the status `merge-gate`. An app of the owner posts `merge-gate`, and it passes a pull request of the owner. | `docs/src/content/docs/contributing/build.md` (part Rules for the main branch) |
| F35 | `entire trail finding` can reply to a finding, resolve it and dismiss it. `entire trail finding add` writes a new finding. | `entire agent-help trail update`, `entire agent-help trail finding` |
| F36 | `entire review` runs a review by several agents on the local branch. It is a command of the labs, so its details can change. | `entire labs`, https://docs.entire.com/guides/configuration/review-profiles.md |
| F37 | The GitHub repository allows auto-merge. It merges by squash only, and it deletes the branch after a merge. | `gh api repos/mu-portal/mu-portal` |
| F38 | `entire trail list --json` gives the status, the phase, the intent, the type and the time of the close of each trail. The trail of a Renovate pull request has no author, so Entire made it with no step by an agent. | `entire trail list --project gh/mu-portal --json` |
| F39 | The spec `developer-workflow` states what the apply guidance of `openspec/config.yaml` names, and that a task runs the tests of the tracking audit. | `openspec/specs/developer-workflow/spec.md` |
| F40 | The audit script treats the values In progress and In review of the Project as the active ones. | `.agents/skills/tracking-audit/audit.py` |
| F41 | The Project has no item at In progress and no item at Next, while four lanes work. Three items are at In review. | `gh project item-list 1 --owner mu-portal` |
| F42 | A test made one trail on one branch and linked a second branch to it. The trail then held two changes, and no second trail came. Within seconds, Entire opened one draft pull request on GitHub for each branch, with the owner as its author. | the test of 2027-01-01 with trail 29 and the pull requests 1248 and 1249, all closed after it |
| F43 | `entire trail update --status closed` refuses a trail that has a change. The phase of such a trail follows its changes: `building`, then `complete` after a merge or `closed` after a close with no merge. | the same test: the command gave the error 409, and `entire trail show 29` gave the phase `closed` |
| F44 | The pull request of a lane exists from its first push, because Entire opens it as a draft. So CI runs at each push of a lane. The page Review and merge opens the pull request only after the reviews. | F42, `gh pr list --head change-editor-front` (made in the minute of its trail), `entire trail show 20` (12 checks passed in the phase `building`) |
| F45 | `entire trail ready` marks a change ready for review, and the draft state of the linked pull request follows. | `entire agent-help trail ready` |
| F46 | Entire has two kinds of plugin. One is a program on the machine that adds a command to the CLI. The other is a hosted service that gets a webhook when a change of a trail opens, changes its draft state, closes or merges, and that can write checks and findings. Entire marks the webhooks and the findings of a plugin as experimental. | `entire agent-help plugin`, https://docs.entire.com/guides/api/plugins/overview.md, https://docs.entire.com/guides/api/plugins/webhooks.md, https://docs.entire.com/guides/api/plugins/trail-findings.md |
| F47 | The project has two review agents now: the presets Code review and Slop. Both run in the cloud of Entire at each push of each branch. They also ran on the draft changes of the test, and they run on the branches of Renovate. | `entire api --to cell /api/v1/gh/mu-portal/agents`, `entire api --to cell /api/v1/gh/mu-portal/runs` |
| F48 | A custom agent has its own instructions, a harness (Claude Code, Codex or Pi), a model, a signal, a trigger (a push, a start by hand or a schedule) and filters for branches and paths. It costs credit for its tokens. In a project of a GitHub organization, only an owner of the organization manages the agents. | https://docs.entire.com/guides/trails/agents.md, https://docs.entire.com/billing.md |
| F49 | An agent of Entire on a machine of the owner works only in a project that Entire hosts. It does not work in a mirror of GitHub. | https://docs.entire.com/guides/trails/agents.md (part Run Agents on Your Own Machine) |
| F50 | `entire review` is a command of the labs. It runs reviewer agents on the machine, such as Claude Code and Codex, with a judge. Its profile is in `.entire/settings.json`, and it delivers its verdict to the machine or to the trail. | https://docs.entire.com/cli-reference/review.md |
| F51 | The findings gate has a lowest severity for each agent. The human review gate counts the approvals on a trail. With a human review gate, the agents run only after the change is ready for review. | https://docs.entire.com/guides/trails/gates.md, https://docs.entire.com/guides/trails/agents.md |
| F52 | CI runs the same jobs for a draft pull request and for a ready one, at each push. It does not run when a draft becomes ready. Entire writes the title and the body of the draft, and for a linked branch the title is the name of the branch. So the job `commits` failed on pull request 1249 of the test. The branches of the four lanes have one to three commits and two to six runs each. | `.github/workflows/ci.yml`, `gh pr view 1249`, `gh run list --workflow ci.yml` |
| F53 | `entire trail rerun-review --agent <id>` starts one agent of the project by hand. | `entire agent-help trail rerun-review` |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | Only a person with access to the GitHub repository as a collaborator can read the trails, the findings and the streams of this project. | A text in an intent or a finding is open to each person with a login of Entire. | accepted | The operator accepted it with a guard: an intent holds nothing private (C16). F33 shows only that a login is needed. | none: no hard choice depends on it |
| A2 | Entire keeps making one trail for each pull request of the mirror, with no step by an agent. | A rule that relies on a trail for each pull request has gaps. | tested | F8 and F38: 26 pull requests have a trail, and the trail of a Renovate pull request has no author. | none: the chosen option does not depend on it |
| A3 | The free presets stay enough for the review of this repository. | The review step of Entire costs money or stops at a limit. | accepted | The operator accepted it with a guard: at a limit the lane tells the owner, and nobody turns on a paid agent (C16). | none: no hard choice depends on it |
| A4 | The CLI of Entire stays able to list each trail with its status, its phase and its intent, so that a script can compare the trails with the issues. | The audit cannot find a piece of work that runs with no trail. | tested | F38: the command gives these fields today. | none: a test shows it |
| A5 | A trail can hold a milestone, a label and an order among trails. | The plans, the phases and the order of the changes have no place. | broken | F31 | none: the option that needs it was not chosen |
| A6 | A branch that the lane links to a trail gets no second trail when its pull request opens. | One issue has several trails. The audit must then take each open trail that names the issue. | tested | F42 | none: a test shows it, and the documentation of Entire is its home |
| A7 | Entire stays reachable for the owner and for each agent session, at no cost for the listing of trails. | Nobody can read what runs. | broken | No evidence supports it for the future. The chosen option of C9 does not need it. | none: the option that needs it was not chosen |
| A8 | Entire keeps opening a draft pull request on GitHub when a branch with a commit joins a trail. | No draft exists at the start. The lane then opens the draft by hand, and the board still follows the events of GitHub. | tested | F42 | none: a test shows it, and the design holds without it |
| A9 | The merge-gate app of the owner can set the field Status of the Project from the events of a pull request. | The board gets no In progress by itself, as today (F41). | accepted | The operator owns the app and chose it as the place (C13). C23 keeps the step by hand until the app sets the status. | none: C23 covers the case that it is false |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which jobs does Entire do in this project? | All four: the record of the sessions, the view of the running sessions, the review, and the work items. | operator | no | yes | yes |
| C2 | For whom are the rules written? | Not decided who joins. The rules hold for one person now and do not break when others join. | operator | no | no | yes |
| C3 | Does the rule stay fixed that the GitHub Project is the one place of the status? | No. The exploration can move the status or the intent of a piece of work to the trail. | operator | no | yes | yes |
| C4 | Does the rule stay fixed that only the owner merges? | No. The exploration can let Entire merge a change that the owner armed, after its gates pass. An agent still does not arm it. | operator | no | yes | yes |
| C5 | What is the work item while a piece of work runs? | The trail. The issue and the Project keep the backlog and the order. From the start of the work, the trail holds the intent, the sessions and the findings, and the draft state of its pull request gives the state. Nobody sets In progress or In review on the Project by hand. | operator | yes | yes | yes |
| C6 | What do the findings of the review agents of Entire become? | A required step. Before the label `review-ready`, the lane handles each open finding of its trail as it handles a finding of CodeRabbit. For the next change pull requests, a record says which service found each confirmed finding. Then the owner decides whether CodeRabbit stays. | operator | no | yes | yes |
| C7 | How does a pull request merge? | The owner arms the auto-merge of GitHub for a pull request, or merges by hand. An agent never arms it and never merges. The gates of Entire are on as one report of readiness. | operator | no | yes | yes |
| C8 | How do the sessions see each other? | At the start of a task, an agent runs `entire session intents`. The stream check stays for the day that others join. The controller is no reason to stop. Two lanes on the same files are. | operator | no | yes | yes |
| C9 | How does the board show that work runs? | The value In progress stays. An automation sets it from the events of the pull request on GitHub: a draft that names its issue sets In progress, ready for review sets In review, and the merge sets Done. The operator first chose to remove the value, and changed the answer after the test (F42). | operator | yes | yes | yes |
| C10 | What does one trail cover? | One issue. The lane makes the trail when the work on the issue starts, and it links each later branch of the issue to the same trail. No step closes the trail, because its phase follows its changes (F43). A pull request with no issue keeps the trail that Entire makes, and no rule reads it. | operator | no | yes | yes |
| C11 | When do the review agents run, and which findings must a lane clear? | The agents run at each push. Before the label `review-ready`, no finding of the severity Medium or higher is open. The lane fixes and resolves it, or it dismisses it with a reason after a yes of the owner. The lane fixes or dismisses a Low finding alone. The comparison with CodeRabbit covers five change pull requests. | operator | no | yes | yes |
| C12 | How does the work land? | As one OpenSpec change to the spec `developer-workflow`, with a plan review, a new Contributing page for Entire, edits of the pages Review and OpenSpec, and a decision page. | operator | no | no | yes |
| C13 | Where does the automation of C9 live? | In the merge-gate app of the owner, which already gets each event of a pull request and has its own credentials. This change states the rule only. | operator | no | no | yes |
| C14 | When does a lane mark its pull request ready? | The pull request stays a draft while the lane builds. After the tests, the implementation review and the suite review pass, and no finding of Medium or higher is open, the lane runs `entire trail ready`. Then `ci-ok` must pass, and the label `review-ready` starts CodeRabbit as today. | operator | no | yes | yes |
| C15 | What changes in CI for a draft? | Nothing. The rules for a lane say: the title of a trail is a conventional commit title, the lane corrects the title and the body of the draft at once after Entire opens it, and the lane pushes a finished unit of work. One Parked issue asks to read the use of the runners again after a month. | operator | no | yes | yes |
| C16 | Do the two assumptions with no proof stand? | Yes, each with a guard. An intent holds nothing private. At a limit of the review agents the lane tells the owner, and nobody turns on a paid agent without the owner. | operator | no | no | yes |
| C17 | Which smaller points hold? | The first line of an intent is `Issue: #<number>`, and the audit reads it. One issue with the label `kind:decision` collects the counts of the comparison for five change pull requests. `entire why` and `entire search` are advice for code with no stated reason, and no gate. If a fix brings new findings of Medium or higher two times, the lane asks the owner. The audit reads only a trail in the phase `building` or with no branch. | agent | no | yes | yes |
| C18 | Which reviews become custom agents of Entire? | Two: one agent for the rules of the project, and one agent for the risk of a change to stored data, callers, scopes, keys and secrets. Each starts by hand at the ready point, because it costs credit. Both take part in the comparison with CodeRabbit. The owner creates them, because only an owner of the organization can. | operator | no | yes | yes |
| C19 | How do the reviews on the machine of the owner meet the trail? | One spike tests `entire review` with its verdict on the trail. Until the spike reports, the suite review and the implementation review keep their own reports. | operator | no | no | yes |
| C20 | What makes the gates of Entire bind? | Now a rule: the gates are on as a report, with findings at Medium, checks as `ci-ok`, up to date as a report only, and no human review gate. The lane clears them, and the owner arms the auto-merge only after the ready report. One follow-up issue asks the merge-gate app to pass only when the gates of Entire pass. | operator | no | yes | yes |
| C21 | Does the project build a plugin of Entire for the status? | No. The events of GitHub give the same signal (F42, F46), and Entire marks its webhooks as experimental. | operator | no | no | yes |
| C22 | Where does the text of a custom agent live? | In the repository. The instructions of the agent in Entire only tell it to read the named pages of the checkout. The new page lists each agent, its trigger and each gate, as the page Review and merge lists the settings of CodeRabbit. The push trigger of the presets leaves out the branches of Renovate. | agent | no | yes | yes |
| C23 | What holds until the merge-gate app sets the status? | The apply guidance keeps the step that sets In progress by hand. A later edit removes the step, after the app sets the status. | agent | no | yes | yes |
| C24 | What does a handoff record hold? | It stays in engram, and it names the trail and the session of Entire. The skills that write and read a handoff are in another repository, so one issue there asks for the fields. | operator | no | no | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C5 | The issue leads and the trail records. The Project keeps each status, and a trail follows its pull request. | A2 | F8, F10 |
| C5 | The trail leads while the work runs. The lane makes the trail at the start of the work, and the Project keeps the backlog and the order. | A4 | F31, F38 |
| C5 | Trails replace the issues and the Project. | A5 | F31 |
| C9 | The value goes, and the open trails show what runs. | A4, A7 | F38, F40 |
| C9 | The value stays, nobody sets it during the work, and the audit reports each issue whose trail and status disagree. | A4 | F40 |
| C9 | The value stays, and the lane sets it in the step that makes the trail. | none | `docs/src/content/docs/contributing/openspec.md` |
| C9 | The value stays, and an automation sets it from the events of the pull request on GitHub. | A9 | F42, F45 |
| C9 | The value stays, and a hosted plugin of Entire sets it from the webhooks of a trail. | A7 | F46 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The number of the issue in the first line of the intent of a trail, in the form `Issue: #<number>` | A new title of the issue changes nothing, because the number stays. | If the issue moves to another repository, it gets a new number. The audit reports a trail whose issue does not exist, and the lane writes the new number with `entire trail update --intent`. | not supported: GitHub does not copy an issue. | If the issue closes as a duplicate, the lane writes the number of the issue that stays. The audit reports an open trail that names a closed issue. | A second trail for the same issue names the same number. The audit takes the open one, and the closed one is history. |
| N2 | The number and the link of a trail | Entire owns both. No file of the repository stores them. Entire writes the link into the body of the pull request. | not supported: the number belongs to the project of Entire, and no file of the repository stores it. | not supported: a trail is not copied. | not supported: two trails do not merge. | A new trail gets a new number. The old pull request keeps the old link. |
| N3 | The option In progress of the field Status of the Project | not supported: the option goes. | Before the option goes, each item with this status moves to Next, and its trail gets the line of N1. | not supported: one Project holds the field. | not supported: an option does not merge with another. | An option with the same name gets a new id. The audit script reads the name, not the id. |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | A merge with no person at the last step, after the checks and the reviews pass | adopt | the index of the documentation of Entire, read for gates and auto-merge | https://docs.entire.com/guides/trails/gates.md | GitHub has auto-merge and the repository already has the rules `ci-ok` and `merge-gate`. Entire does not merge a mirror by itself (F24). |
| P2 | One place for the findings of several review agents, with a state for each finding | adopt | the index of the documentation of Entire, read for agents and findings | https://docs.entire.com/guides/trails/agents.md | Entire already holds the findings with a state and a reply for each one (F11, F35). No new store is needed. |
| P3 | A view of what each running agent session works on | adopt | the index of the documentation of Entire, read for sessions and streams | https://docs.entire.com/guides/sessions/stream-sessions.md | `entire session intents` and `entire stream list` already give it (F5, F6). |
| P4 | A board that follows the state of the work with no step by hand | adopt | the index of the documentation of Entire, read for plugins and webhooks | https://docs.entire.com/guides/api/plugins/webhooks.md | Entire opens a draft pull request for a linked branch (F42), so the events of GitHub carry the state. A plugin of Entire gives the same signal through webhooks that Entire marks as experimental (F46). |
| P5 | A reviewer that knows the rules of the project and runs with no step by a lane | adopt | the index of the documentation of Entire, read for agents | https://docs.entire.com/guides/trails/agents.md | A custom agent of Entire takes its own instructions and runs in the cloud (F48). An agent on the machine of the owner is not possible for a mirror (F49). |

## Walkthrough

<!-- One real session of use from its first command, as a list, with each visible thing -->

1. The controller chooses the next item. It takes the items at Next, and it drops each item that an open issue blocks and each item that an open trail names. The issue 746 is the first one left.
2. The controller opens a workspace for the lane with `agent-workspace open`. The lane runs `entire session intents` and reads one line for each session:

   ```text
   Deliver the terminal client lane: issues 746, 1030 and 981
     claude-code · 18a50ed9 · change-editor-front · seen 4m ago
   ```

3. The lane makes the trail from its branch:

   ```text
   entire trail create --title "feat: bind an editor to the pane tab in front" --type feature --body "Issue: #746
   An editor follows the pane tab in front. One OpenSpec change, one pull request."
   ```

   At the first push, Entire opens a draft pull request. The lane corrects its title and writes its body with `Closes #746`. The automation then sets In progress on the board.
4. The lane writes the artifacts of the change and runs the plan review. It links the branch of the plan to the same trail with `entire trail link`. Entire opens the draft for that branch with the name of the branch as its title, and the lane corrects the title and writes `Part of #746`.
5. The lane builds and pushes. The review agents of Entire run at each push. `entire trail finding list` shows each finding:

   ```text
   ID            SEV     STATUS  FRESHNESS  LOCATION                         SUMMARY
   01MB97T3SV7Q  Medium  open    current    crates/mu-core/src/rules.rs:809  If a rule with an open capture ...
   ```

6. The lane runs the tests, the implementation review and the suite review. Then it handles each open finding: it compares the claim with the code, fixes it and runs `entire trail finding resolve`, or it asks the owner one question about the ones that are wrong and then runs `entire trail finding dismiss` with the reason.
7. The lane starts the two custom agents by hand with `entire trail rerun-review --agent <id>` and handles their findings. Then it runs `entire trail ready`. The pull request is ready for review, and the automation sets In review. After `ci-ok` passes and no finding of Medium or higher is open, the lane adds the label `review-ready` and handles the findings of CodeRabbit.
8. The lane writes the counts of the comparison as one comment on the issue of the comparison. Then it tells the owner that the pull request is ready, with the gates of `entire trail show`:

   ```text
   Gates:
     - checks      passed
     - findings    passed
     - up_to_date  passed
   ```

9. The owner merges, or arms the auto-merge of GitHub. The merge closes the issue, and the Project sets Done.
10. The lane links the branch of the archive to the trail, and the owner merges that pull request. The phase of the trail is then `complete`. The lane runs the tracking audit, which prints `no gaps`.


## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | Entire is not reachable. | designed-out | C9 and C13: the board follows the events of GitHub. A lane can open the draft by hand (A8). |
| R2 | The auto-merge that the owner armed merges a pull request with an open finding, because GitHub does not read the gates of Entire. | accepted | C20: the operator chose the rule now and the merge-gate app later. |
| R3 | Each fix starts the agents again, and new findings come with no end. | designed-out | C17: after two rounds of new findings of Medium or higher, the lane asks the owner. |
| R4 | The free presets reach a limit, or a custom agent costs more than the owner expects. | accepted | C16 and C18: the operator accepted the limit, and a custom agent starts only by hand. |
| R5 | A person outside the project reads an intent or a finding. | designed-out | C16: an intent holds nothing private. |
| R6 | A new draft is red in CI, because Entire wrote its title and its body. | designed-out | C15 and F52: the lane corrects both at once, and the run for an edit is cheap. |
| R7 | The merge-gate app does not set the status yet, and the rules already dropped the step by hand. | designed-out | C23 |
| R8 | The workflow of the Project that sets In review for a linked pull request also acts on a draft, and it works against the automation. | designed-out | The item of `## Not yet specified` about this workflow: the design reads the documentation of GitHub and turns the workflow off if it acts on a draft. |
| R9 | The instructions of a custom agent and the pages state a rule two times, and they drift apart. | designed-out | C22 |
| R10 | The labs command `entire review` changes or goes. | designed-out | C19: a spike only. No rule depends on it. |
| R11 | The controller session edits the setup of Entire while the change edits the same files. | designed-out | C8: the lane reads the intents of the sessions at the start. The existing rule says that two changes in progress do not edit the same files. |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C5, C9, C10, the options of C5 and C9, N1 to N3, F42, F43 | O1 |
| old-data | F8, F9, F41, N1, N3, the trails 20, 24, 25 and 26 | O2 |
| evidence | A1 to A9, C1 to C24 against the answers of the operator in the conversation, F42, F47 | O3 |
| cells | each row of `## Choices` | none |
| undecided | the ten steps of `## Walkthrough`, `## Parts`, R1 to R11 | O4 |
| unasked | `## Parts` against the question of `## Problem`, C13, C19, C20, C24 | none |
| prior-art | P1 to P5 with their sources | none |
| contradiction | C11 against C14 and C18, C5 against C9, K3 against C22, K5 against C8 | none |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C9 | A trail with no pushed commit has no pull request (F42: the draft comes with the first commit). In that time the automation sees nothing, and the board shows Next for work that runs. A controller that reads only the board gives the issue to a second lane. | fixed | Step 1 of the walkthrough: the controller also drops each item that an open trail names. C17: the audit reads a trail with no branch. | yes |
| O2 | C10 | The trails that exist have no line `Issue: #<number>`. An audit that follows C17 reports each running one as a trail with no issue. | fixed | C17 limits the audit to a trail in the phase `building` or with no branch. The item of `## Not yet specified` about the running trails gives them the line one time. | yes |
| O3 | C11 | The row said that the agents run at each push, but F27 says only that an open change counts as ready. A draft is not an open change, and C14 keeps the pull request a draft. Then no finding comes before the ready point. | refuted | F47: both presets ran on the draft changes of the test, at the push. | yes |
| O4 | C18 | No row says who pays attention to the credit of a custom agent, or which model it uses. A builder can start a costly model at each round. | fixed | C18: each custom agent starts by hand at the ready point. The item of `## Not yet specified` about the model leaves the model and the budget to the owner. | yes |

## Not yet specified

<!-- What is still open, as a list. None. when nothing is -->

- The names of the new gaps of the audit script, and what the script prints when it cannot reach Entire.
- Whether the workflow of the Project that sets In review for a linked pull request acts on a draft. The design reads the documentation of GitHub before the work depends on it.
- How the rule for open findings treats a finding with the freshness `stale`. The design reads the documentation of Entire first.
- The harness, the model and the budget of each custom agent. The owner decides them when the agents are made.
- The one-time step that writes the line `Issue: #<number>` into the intents of the trails that run when the change lands.
- The file names of the new Contributing page and of the decision page.
- The text of the ready report that a lane gives to the owner.
- The order between the work in the merge-gate app and the edit that removes the step by hand (C23).
- The issues outside this change: the status automation and the gate check in the merge-gate app, the handoff fields in the repository of the skills, the spike of `entire review`, the Parked issue about the use of the runners, and the decision issue of the comparison.
