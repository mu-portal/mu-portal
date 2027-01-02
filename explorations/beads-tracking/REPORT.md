# Exploration: beads as the tracking tool, and Entire as the system of record

Date: 2027-01-02. Tools: `bd` 1.5.1, `dolt` 2.6.0, Entire CLI 0.14.1. The prototype and each evidence file are on the branch `explore-beads-tracking`, in `explorations/beads-tracking/`. Nothing in the live tracking changed.

## Result

1. The import works. All 590 issues and the 6 milestones went into a beads database, and each field came back equal in a comparison of the export with the input.
2. The daily flow works, and it is better than today for agents on one machine. A claim is atomic, `bd ready` knows the blockers, and a read needs no call to the GitHub API.
3. Two machines are the weak point of the default setup, where each machine has a database of its own and a sync. Two agents on two machines can claim the same item before they sync, and beads settles that with no message to the agent that lost. One Dolt server for both machines removes that fault: it refused the second claim at once in the test.
4. Beads has more than a flat list. An imported plan is an epic, and beads reads it as a molecule with progress and waves. A formula makes the steps of a change into items, and a gate of beads reads the merge of a pull request. A schema checks the custom fields.
5. Beads does not free the repository from GitHub. CI on Namespace runners, Renovate, CodeRabbit and cargo-dist each need GitHub, and Entire documents no mirror from Entire to GitHub. The switch of the system of record is not possible now.
6. Recommendation: the mixed form. Beads holds the work, GitHub Issues stays as the public intake, and the work goes through the trails of Entire, whose pull requests stay on GitHub. The live data is on one Dolt server that both machines reach, with a copy in a store that is not the git remote of the code. Enter it through a pilot that has a way back. The reason is the flow of the agents, and not the switch to Entire.

## 1. The trial import

`capture.py` read each issue with its labels, milestone, Project fields, parent, sub-issues, blockers, comments and closing pull requests. It used 12 GraphQL calls, one at a time, and it read the `x-ratelimit-remaining` header after each call. `to_beads.py` made 596 rows, and `trial.py` imported them and compared the export of beads with the rows. Run: `uv run --script trial.py .data/beads.jsonl --dir .data/trial`.

The data of today: 247 open and 343 closed issues, 284 issues with a parent, 26 parents, 118 `blocked_by` links, 299 comments and 97 issues with a priority.

| What | In beads | Result |
|---|---|---|
| Number | The id `gh-<number>`, and the same value in `external_ref` | Clean. #1253 is `gh-1253` |
| Title, body, author, dates, comments | The same fields | Clean |
| Closed, with the reason | `closed`, with `close_reason` `completed` or `not planned` | Clean |
| `blocked_by` | A dependency of the type `blocks` | Clean. `bd ready` and `bd blocked` use it |
| Parent and sub-issue | A dependency of the type `parent-child` | Clean. The limit of 100 sub-issues is gone |
| Labels | Labels, unchanged | Clean |
| Kind label | The type of the bead, from the first kind label in a fixed order | Meaning changes. 97 issues have two or more labels. The types `change` and `idea` are custom types, and the epic views of beads do not read a custom type |
| Status of the Project | Parked is `deferred`, Next is `open`, In progress is `in_progress`, In review is the custom status `in_review`, Done is `closed` | Meaning changes. A plan or a themed parent must be `open`, because beads never shows a child of a deferred parent as ready. The test found this |
| Priority | P0, P1 and P2 are 0, 1 and 2 | Meaning lost. Beads has no empty priority, and 493 issues have none. The import gives the priority of the parent, or 4. The old value stays in the metadata |
| Milestone | The label `phase:<n>`, and one bead of the type `milestone` with the text of the milestone | Meaning changes. Beads has no milestone field |
| Order of the sub-issues | The metadata field `order` of the child | No place in beads. `bd ready` sorts by priority or age only, and beads orders work with blockers. `views.py next` computes the next change |
| The change folder of OpenSpec | The field `spec_id` of beads | Not in the import yet. The test set it by hand, and `bd list --spec` finds the item |
| The board, its workflows and the linked pull requests | Nothing | No place in beads. There is no web page, and no event of a pull request changes a bead |
| `#<number>` in a body or a comment, 1,731 places | Text | It stays text, and no tool turns it into a link |
| A picture in an issue, 1 issue | A link to GitHub | It stays on GitHub |

`bd github pull` is the import that beads ships. It was tested on two issues. It gives a long id from the time, always the type `task`, and no parent, blocker, status or priority. So the migration needs the importer of this prototype.

`bd init` writes more than a database. Without flags it wrote 19 files, among them `AGENTS.md`, `CLAUDE.md`, `.claude/settings.json` and a set of git hooks, and it pointed `core.hooksPath` at them. With `--skip-agents --skip-hooks` it writes only its own files under `.beads/`.

## 2. The daily flow

`demo.py` runs the flow on a copy of the trial database, and `evidence/daily-flow.md` holds each command with its output.

| Step | Command | What the run shows |
|---|---|---|
| What is next | `views.py next` | Phase 2 has 19 of 103 changes left. The next one in the order of the plans is `gh-907` |
| The owner chooses | `bd undefer gh-907`, `bd priority gh-907 1` | `bd ready` then lists only the chosen items with no open blocker |
| An agent claims | `bd update gh-907 --claim` | Status `in_progress` and the holder. A second agent gets `issue already claimed by agent-a` and exit status 1 |
| The pull request opens | `bd update gh-907 --status in_review --set-metadata pr=1300` | The custom status |
| A review defers a row | `bd create ... -l kind:followup -s deferred --deps discovered-from:gh-907` | The follow-up names the bead that it comes from |
| The merge | `bd close gh-907 --reason ...` | `views.py next` moves to the next change |
| A blocker | `bd update gh-347 --claim` | Refused: `gh-347 is blocked by [gh-346]` |
| Overview and triage | `views.py overview`, `views.py triage`, `bd epic status` | Counts by status, type and phase, the items in work with their holders, and the parents whose children are all closed |

The overview reads the whole database in one call of `bd export`, in less than a second. The same read from GitHub needs 12 calls and the rate limit.

### Epics, molecules, formulas, custom types and custom fields

`features_test.py` runs these cases on a copy of the trial database, and `evidence/features.md` holds the output.

Epics and molecules. The import makes each plan and each themed parent an epic. Beads reads an epic with children as a molecule, so these commands work on the imported data with no more work:

- `bd mol progress gh-549` prints 81 of 100 for the plan of Phase 2.
- `bd ready --parent gh-549` lists the ready work of one plan.
- `bd epic status --eligible-only` and `bd mol stale` list the parents whose children are all closed. They found #1210 and #192.
- `bd swarm validate gh-549` sorts the open items of the plan into waves by their blockers. It found 18 items in the first wave and 1 in the second. So the order of the plan is mostly a choice of the owner and not a dependency. Beads has no field for such a choice, and the metadata field `order` keeps it.

The epic views read only the type `epic`. In the test, a parent of the custom type `change` with one closed child was not in `bd mol stale`, and the same parent as an epic was. The audit of the prototype reports such a parent for each type.

Formulas. A formula is a TOML file under `.beads/formulas/` that names steps, their order, variables and gates. It is a file in the tree of git, so a pull request reviews it. The prototype has one, `formulas/mu-change.formula.toml`, for the life of one change: propose, review the plan, apply, merge, archive, audit. The test shows this:

- A variable with a pattern or a list of values refuses a wrong value before beads writes an item.
- `bd mol bond mu-change gh-907 --ref life` puts the steps under the imported change. The ids are readable, such as `gh-907.life.apply`.
- `bd ready` lists only the step whose earlier steps are closed.
- The change cannot close while a step is open. So a change cannot lose its archive or its audit.
- `bd mol distill` writes a formula from an epic that exists. The test ran it as a dry run on #1210.

Gates. The step `merge` of the formula has a gate of the type `gh:pr`. The agent writes the number of the pull request into the gate. `bd gate check` then runs `gh pr view` one time for each open gate and closes the gate after the merge. In the test it read one merged pull request and opened the next step. This is the answer of beads to the question of what sets a status at the merge. It needs a poll, and it needs GitHub.

Wisps. `bd mol wisp` makes the same steps as items that do not sync and that are not in the export. That fits a round that needs no history, such as one triage round of the controller.

The cost of a formula for each change is 8 items for one change, and 45 changes are open. `bd ready` then lists the change and its next step. The steps also say what `tasks.md` of OpenSpec and the trail of Entire say, so a formula with many steps holds one state two times. A short formula for the tail, which is merge, archive and audit, has less of that cost.

Custom types and statuses. The import uses the custom types `change` and `idea` and the custom status `in_review`. A custom type can require sections in the text of an item with `lint.sections.<type>`. In the test, `bd lint` reported the missing sections of two changes, because the body of an imported change is short and points to its proposal.

Custom fields. A custom field is a key of the metadata of an item. A schema in `.beads/config.yaml` gives each key a type, a list of values or a range. With the mode `error`, beads refused the text `abc` for the number field `order`, and the value `phone` for a field with four allowed values. `bd list --metadata-field` and `--has-metadata-key` filter on a key. They read only a key of the top level: the filter on `gh.status` found no item, and the key `gh` is on 596 items. So the importer must write flat keys, such as `gh_status`. The prototype still writes the nested form.

Beads also has fields of its own that the import does not use yet: `spec_id`, `design`, `acceptance`, `notes`, `estimate`, and a date for `due` and for `defer`.

## 3. The hard parts

The owner chose one Dolt server for the data. So this section starts with the hard parts of that setup. Its last part holds the findings for the two setups that were not chosen, because those findings are the reason for the choice.

### One Dolt server for all checkouts

`server_test.py` runs this case, and parts B1 to B8 of `evidence/server.md` hold the output.

Beads can use a `dolt sql-server` in place of the database in the checkout. The test started one on a loopback port and connected two clones to its one database.

- The second clone needed no setup of beads, because `.beads/metadata.json` in git names the server.
- A linked worktree of the first clone used the same database, also with no setup. Its claim of an item that another clone held was refused.
- One clone claimed an item, and the other clone was refused at once: `issue already claimed by agent-a`. There is no sync step between them.
- Eight agents in two clones claimed one item at the same time. One got it.
- 48 creates from 16 processes in two clones took 2.4 s, with a median of 0.8 s. The same case with the database in the checkout took about 20 s, with a slowest write of 18.8 s. The import of 596 rows took 1.5 s, and 8 s before.
- The server pushed a copy to a store with `bd dolt push`. That copy is the backup, and it is what a job with no access to the server reads.
- With the server down, no command of beads works, not even `bd ready`. So there is no work offline.

An agent runs no sync with the server. Each command reads and writes the one database, so the other clone sees a change at once.

- With no store, `bd sync` stops with an error. It offers to take the git remote of the code as the Dolt remote, and `bd sync --yes` accepts that. On a public repository that publishes the tracking data. So the setup names the store as the Dolt remote, or it sets `BD_NO_REMOTE_ADOPT=1`.
- With a store, `bd sync` pulls from the store and pushes to it. That only renews the copy. It changed no file of git in the test. So the copy is a job with a schedule on a machine that reaches the server, and it is no step of an agent.
- A job with no access to the server reads the copy. In the test, `dolt clone` of the store and one query gave the status and the holder of an item. The copy is as old as its last push.
- `close_merged.py` writes, so it needs the server. A job of CI on GitHub cannot reach a server in the homelab. So the close runs in the step after the merge on a Mac, or in a job in the homelab. The audit reads, so it can run on a Mac against the server, or in CI against the copy. The prototype of the audit reads only through `bd export`, so the read of a copy is not built.

The cost is a service that both machines reach, with TLS and a password. Beads reads the password from `BEADS_DOLT_PASSWORD` or from a credentials file, and never from a file in git. The host and the port are in `.beads/metadata.json`, which is public in a public repository. Beads can also read them from environment variables or from a file in the home directory. The test did not cover that, and it did not cover TLS, a password or a server on another host.

The data is not in a commit. Git tracks only four small files under `.beads/`, as part B1 shows. So a squash merge changes nothing in beads, and a status is not tied to a branch. Each checkout sees a status as soon as the agent writes it.

The answer to question 4 of the issue follows from this. An agent cannot set a status in the commit of its work. It sets the status with a command, and the status holds at once.

### The line of a pull request, and what sets each status

The repository squashes with the body of the pull request as the commit message. So a trailer in the body reaches `main`. `close_merged.py` reads `Closes: <bead id>` from a range of commits and closes each bead. The test closed `gh-645` from such a commit.

The gate of beads is a second way to the same event, as the part about formulas shows. The trailer needs no call to GitHub and works for each host of the repository. The gate needs `gh` and a poll. Both can run together.

`bd orphans` cannot do this work. In the test it found only the form `(gh-907)` in a subject, it did not find the trailer, and it skipped a bead with the custom status `in_review`.

| Event | Status | What sets it |
|---|---|---|
| A new item | `deferred` | `bd create -s deferred` |
| The owner chooses it | `open` | `bd undefer`, and `bd priority` |
| The work starts | `in_progress`, with the holder | `bd update --claim`, by the agent |
| The pull request opens | `in_review` | `bd update --status in_review`, by the agent |
| The merge | `closed` | `close_merged.py --apply`, in the step after the merge or in a job on `main` |
| The work opens again | `open` | `bd reopen` |

The table shows the steps with one Dolt server. With a database in each checkout, which is the second choice, the agent also runs `bd sync` before and after the claim.

A pull request writes `Closes: <bead id>` for the item that it finishes, `Part of: <bead id>` for an archive or a follow-up, and `Closes: none` with the reason for a trivial fix. A bead id is `gh-907` or `mu-kcj`. A proposal writes "tracked by bead <bead id>".

### A person outside the project

Beads gives such a person nothing. There is no page, and a write needs push access to the ref. So GitHub Issues stays open with the two templates that exist. A maintainer or an agent imports a report with the same mapping, and the bead gets the id `gh-<number>`. The pull request for it writes `Closes: gh-<number>` and also `Closes #<number>`, so GitHub closes the public issue at the merge. The public view of the backlog and of the milestones goes away, unless the site gets a page that a script makes from the export. That page is not built.

### The old numbers

A bead that comes from GitHub keeps the number of its issue under the prefix `gh`, so a reader finds #1253 as `gh-1253`. The repository holds 2,109 `#<number>` references to issues and 308 issue links in 524 files of archived changes, and the history of `main` holds 132 `Closes #` and 181 `Part of #` lines. The changelog, the change notes and the pages hold none. All of them keep their meaning while the old issues stay on GitHub as a closed archive. Do not delete or transfer an issue.

A bead that starts in beads gets a short id of letters and digits under the prefix `mu`, such as `mu-gn7w`. The two prefixes keep the two kinds apart. So the id says where an item comes from, and an import of a later public issue cannot write over a bead that started in beads. The setting `allowed_prefixes` of beads names the second prefix. The import, a claim, the children of a plan and the blockers all worked with both prefixes.

The first proposal was `mu-<number>` for an imported item. A test showed its fault. With the counter of beads on, the first two new items got the ids `mu-1290` and `mu-1291`, and GitHub already gave out both numbers.

### The audit

`audit_beads.py` is the prototype. It reads beads one time, the OpenSpec folders, a range of commits and the trails of Entire.

- Five of the 16 gaps of today cannot happen in beads, because one field holds the status and the type: `not-on-board`, `closed-not-done`, `open-but-done`, `no-status` and `no-label`.
- It keeps the gaps of the plans and of the changes: `change-not-in-plan`, `next-out-of-order`, `change-names-no-bead`, `change-bead-status`, `archived-change-bead-open`, `duplicate-body`.
- New gaps for the commits: `commit-names-no-bead` and `merged-not-closed`.
- New gaps for Entire: `work-no-trail`, `trail-bead-not-in-work`, `trail-names-no-bead` and `bead-has-two-trails`. The last one also catches a double claim of two machines.

Against the trial database and the live trails it reported one gap that is real today: each child of the themed parent #192 is closed, and the parent is open.

### The first line of the intent of a trail

The line becomes `Issue: <bead id>`. The audit also reads the old form `Issue: #<number>` as `gh-<number>`, so no trail needs an edit. Of the 50 trails of today, 5 have the line, 3 run, and those 3 are pull requests of Renovate with no intent.

### The two setups that were not chosen

The first is the default of beads: a database in each checkout, and a sync through the git remote of the code. `sync_test.py` builds a bare git remote, two clones and a linked worktree. `evidence/sync.md` holds the run.

- The data is not in the tree of git. It is a Dolt database under `.beads/`, which `.gitignore` leaves out. `bd dolt push` sends it to the git remote as the ref `refs/dolt/data`, and it also makes the branch `__dolt_remote_info__`. The 596 beads take 1.2 MB on the remote. The first push also commits `.beads/config.yaml` on the current branch.
- Each worktree of one machine uses the database of the primary checkout. So all agents of one Mac see one state at once.
- 16 processes wrote 48 beads at the same time, half of them from a linked worktree. Each write passed, and no bead was lost. The writes run one after the other: the median was 3.0 s and the slowest was 18.8 s.
- 8 agents claimed one item at the same time on one machine. One got it, and 7 were refused.
- Between two machines, `bd sync` pulls, merges and pushes. Changes to other fields of one item both stay. Changes to the same field end with the later one, and only the machine that syncs second prints a notice.
- Two machines claimed the same item before a sync. The later claim won. The agent that lost got no message at its next sync. It learned it only from `bd heartbeat`, or from an update with `--if-assignee`, which stops with exit status 13. A plain `bd update --status` by the agent that lost still passed.
- A sync before and after the claim closes most of that gap. In the test, the second machine synced first and was refused.
- A squash merge changes nothing in beads, because no bead is in a commit. So a status is not tied to a branch. Each worktree and `main` see it as soon as the agent writes it. The merge guard of this machine refuses `git merge --squash` for an agent, so the test did not run the merge itself. It shows the tracked files and the refs.

The second is a store that is not the git remote of the code, with the same sync. Parts A1 and A2 of `evidence/server.md` hold the run. The Dolt remote of beads can have an address of its own: another git repository, DoltHub, a bucket or a directory. The test used a directory.

- After the push, the git remote of the code held only `main`. It had no `refs/dolt/data` and no branch `__dolt_remote_info__`.
- The store took 1.2 MB. A second clone got the data with `bd bootstrap`, because the address is in `.beads/config.yaml` in git. A claim on one clone reached the other through `bd sync`.
- The sync is the same as before, so two machines can still claim one item before they sync.
- With such a store, beads writes nothing to the public repository but four small files, and the question of what the mirror of Entire does with the ref goes away. The tracking data is as private as the store.

## 4. The system of record

The facts come from the help of the Entire CLI and from docs.entire.com, read on 2027-01-02.

Known:

- Entire can host a repository with no GitHub origin. The way in is one copy: "The GitHub repository stays live but is no longer synced with Entire." Issues, pull requests and releases do not move.
- A public repository on Entire "can be cloned by anyone signed in to Entire". Git reaches it through an `entire://` remote with a helper program, or over plain HTTPS with a token. A read of the public mirror over HTTPS with no token got the answer 401, and the same read with the login token of the CLI worked.
- Entire merges a change of a repository that it hosts, with gates and branch rules.
- The CI vendors of Entire are Depot, Buildkite, Dagger, RWX and Pulumi. Namespace is not one of them, and the decision of 2027-01-01 keeps CI on Namespace runners. Namespace runs the jobs of Buildkite on a queue of its own, so Buildkite is a path that keeps the compute on Namespace. That path is not tested. The gate that reads the checks of GitHub works only for a mirror of GitHub.
- Renovate and CodeRabbit have no support for Entire as a platform. cargo-dist supports only GitHub as its CI, and its release starts from a tag on GitHub.
- The mirror of today holds only branches and tags.

The documentation of Entire gives no answer to these questions:

- How a push to Entire reaches GitHub. No command and no page describes a mirror in that direction.
- Whether Entire accepts and keeps `refs/dolt/data`. The migration page gives no list of the namespaces that Entire supports.
- Whether Entire can squash, and what the message of its merge commit is.
- How a result of GitHub Actions becomes a gate of a repository that Entire hosts.
- How a person with no write role sends a change.

So beads removes one of the four ties, and each of the other three keeps GitHub as the system of record. In its default setup, beads also adds a tie of its own, because its sync uses a ref on the git remote. A store of its own or a Dolt server removes that tie.

The owner decided on 2027-01-02 that GitHub stays the primary host for now. The beads pilot comes first. After it, a test on a scratch repository of Entire answers the open questions, with a run of CI on Buildkite and Namespace.

## 5. The options

| | Stay on GitHub | Move all to beads | Mixed: beads for the work, GitHub for the intake |
|---|---|---|---|
| What it is | Issues, Project, plans and milestones as today | Issues off on GitHub. Each item is a bead | Each work item is a bead. GitHub Issues takes reports from outside. Pull requests stay |
| Cost | None | One change to about 15 rule files, three scripts, the cut-over of 247 open items | The same as "move all", plus one intake step |
| Gives | The board, the automation of the Project, a public backlog | One status, atomic claims, `bd ready`, no rate limit, plans with more than 100 items | The same, and a public place for a report |
| Gives up | Nothing new. The status stays a step by hand, and a bulk read stays slow | The public intake and the public backlog | The board and the public backlog |
| Risk | Low | High for a public repository | Medium. A young tool, a layer of scripts that the project must own, and either the sync of two machines or a server to run |
| The way back | Not needed | Hard after the issues close | Cheap until the cut-over, because the ids keep the numbers |

A fourth form keeps GitHub as the record and uses beads as a local copy with `bd github sync` in both directions. It holds each state two times, and the sync of beads does not carry parents, blockers or the status. It is not recommended.

Recommendation: the mixed form. If the only goal is a status that no person sets by hand, "stay" is cheaper. The mixed form pays for the work of many agents at one time.

## 6. The migration plan for the mixed form

| Phase | What happens | Done when | The way back |
|---|---|---|---|
| 0. Prove the place of the data | Run a Dolt server on a host that both Macs reach, with TLS and a password, and a store for its copy. Repeat the claim test from both Macs. Decide the open points below | A claim on one Mac is refused on the other, and the copy restores on a clean machine | Stop the server and delete the store |
| 1. Shadow | `.beads/` comes to `main` with `bd init --skip-agents --skip-hooks --server --external`. A one-way import from GitHub runs on request. Agents can read `bd ready` and the views. GitHub stays the record | Both audits agree for one week | Delete `.beads/`, the database and the store |
| 2. Pilot | The follow-ups and one plan are tracked in beads. Their issues get one comment that names the bead. A claim is one command, and the server refuses a second one. `close_merged.py` runs after each merge, on a machine that reaches the server | One plan closes with no double claim that the audit missed | A script writes the status of each pilot bead back to its issue |
| 3. Cut-over | A last import. The Project and its workflows go off. The rule files change in one pull request, with one OpenSpec change for the spec `developer-workflow`. The open issues stay as they are for one phase, with a pinned notice | The audit on beads has no gap | Turn the Project on again, and write the status back from the export |
| 4. Clean up | Close the old open issues with a comment that names the bead. Remove the GitHub parts of the audit | No open issue on GitHub is a work item | Not cheap. This is the point of no return |

The files whose rules change:

- `docs/src/content/docs/contributing/openspec.md`: the whole part "GitHub Project"
- `docs/src/content/docs/contributing/entire.md`: the trail of an issue and the first line of the intent
- `docs/src/content/docs/contributing/review.md` and `spikes.md`: the issue of a change, of a decision and of a spike, and the follow-ups
- `AGENTS.md`: "Where things live" and "Tracking duties"
- `CONTRIBUTING.md`: the name of the page
- `openspec/config.yaml`: the context line "Each change is tracked by one GitHub issue", the first proposal rule, and the guidance of `apply` and `archive`
- `.agents/skills/tracking-audit/`: `SKILL.md`, `audit.py` and `test_audit.py`
- `.github/pull_request_template.md` and `.github/ISSUE_TEMPLATE/idea.md`
- `.github/workflows/games-report.yml`: it opens an issue for a failed run of the games
- `.beads/`: new. It holds `config.yaml` with the custom types, the custom status and the schema of the fields, `metadata.json` with the place of the data, and `formulas/`
- `mise.toml` and `renovate.json`: the pins of `bd` and `dolt`, and the task of the audit
- Outside the repository: the skills `wrap`, `post-merge`, `pr-triage` and `openspec-review` file follow-ups with `gh`, and three engram records state the rules of today (`7xmgvgbpz3`, `crcqe91rd2`, `nez65decpy`)

## Not tested

- A push of `refs/dolt/data` and of the branch `__dolt_remote_info__` to GitHub. Beads documents it. The test used a bare repository on disk, because a push to the public repository is a write.
- A Dolt server on another host, with TLS and a password, and the real second Mac. The test used a server on the loopback address and two clones on one machine.
- A store at another git repository, at DoltHub or in a bucket. The test used a directory.
- The other server forms of beads: the shared server of one machine, the proxied server, the team server and `bd serve`. Beads marks the last three as experimental.
- A formula with a loop, with a branch or with parts of other formulas.
- `git merge --squash` itself, because the merge guard refuses it for an agent.
- The JSONL export in the tree of git as a status that follows a branch. Beads calls that file an export and not the source of truth.
- An upgrade of `bd` with a change of the schema, and the growth of the Dolt history over months.
- `bd github push`, because it writes to GitHub.

## Decisions

The owner decided these points on 2027-01-02:

1. The direction is the mixed form, entered through the pilot. The work goes through the trails of Entire.
2. A bead that comes from GitHub has the id `gh-<number>`. A bead that starts in beads has the short id of beads under the prefix `mu`.
3. The data is on one Dolt server, and the homelab runs it.
4. A change keeps the custom type `change`. The audit reports a parent whose children are all closed.
5. No OpenSpec proposal comes now. The cut-over needs one small change, because the spec `developer-workflow` names the tracking of today.
6. GitHub stays the primary host of the repository. The move to Entire waits for the pilot and for a test on a scratch repository.
7. A plugin `entire-beads` for the Entire CLI is wanted, and its build waits.
8. The Macs reach the server through Tailscale, with TLS on the port, and beads logs in with a user and a password, for now. `phase-0-brief.md` lists the login methods of Dolt and which of them beads can use.

These points are open:

1. The place of the copy of the data. Recommended: a store of its own, which is not the git remote of the code.
2. Whether the public loses the view of the backlog, or the site gets a page from the export. Recommended: decide after the pilot.
3. How much of a change a formula holds. Recommended: a short formula for the tail, which is merge, archive and audit, with the gate for the pull request. Try it on one plan in the pilot.
