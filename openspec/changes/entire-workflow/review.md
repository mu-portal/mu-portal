---
verdict: approve
phase: plan
reviewed_at: 2027-01-01T20:57:27+00:00
head: 867cf9a9d7b3872f87f253fab87ef3b6afd2ddfd
round: 3
next_id: 21
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| See how the workflow should change now that the project is integrated with Entire | goal | The tracking audit reports an issue in work that no trail names; The tracking audit reports a trail whose issue is not in work; The tracking audit reports trails that it cannot read |
| See how the instructions should change: openspec and the other general instructions | goal | The OpenSpec context and apply guidance point to the pages |
| One trail tracks the work on one issue while the work runs. When the work starts, the lane makes the trail, and the first line of its intent is `Issue: #<number>`. The lane links each later branch of the issue to the same trail. The issue and the Project keep the backlog and the order. | what-changes | The tracking audit reports an issue in work that no trail names; The tracking audit reports a trail whose issue is not in work |
| The pull request of a change is a draft while the lane builds. After the tests, the implementation review and the suite review pass, and no finding of Medium or higher is open on the trail, the lane marks the pull request ready with `entire trail ready`. Then `ci-ok` must pass, and the label `review-ready` starts CodeRabbit as today. | what-changes | task 3.2 |
| The findings of the review agents of Entire become a required step. The lane fixes a finding and resolves it, or it dismisses the finding with a reason after the owner agrees. The lane handles a finding of Low alone. | what-changes | task 3.1 |
| Two custom review agents of Entire join the two presets: one for the rules of the project, and one for the risk of a change to stored data, callers, scopes, keys and secrets. A lane starts each one by hand at the ready point. The text that each agent follows is a file of the repository. | what-changes | task 3.1; task 3.2; task 4.1 |
| A comparison of the findings of Entire with the findings of CodeRabbit runs for five pull requests that implement a change. One issue with the label `kind:decision` collects the counts. Then the owner decides about CodeRabbit. | what-changes | none |
| The gates of Entire are on as a report of what is ready. GitHub still merges, under the checks `ci-ok` and `merge-gate`. The owner arms the auto-merge of GitHub or merges by hand, and an agent does neither. | what-changes | task 3.1; task 3.4 |
| At the start of a task, a lane reads the intents of the running sessions with `entire session intents`. The check for live streams stays as it is. | what-changes | none |
| The tracking audit reads the trails. It reports an issue at In progress that no running trail names, a running trail that names an issue that is not in work, and two running trails that name one issue. | what-changes | The tracking audit reports an issue in work that no trail names; The tracking audit reports a trail whose issue is not in work; The tracking audit reports trails that it cannot read |
| A new Contributing page, "Entire", holds these rules. The pages "Review and merge" and "OpenSpec and the GitHub Project" change with it, and a new decision page records the choice. `AGENTS.md` and the apply guidance in `openspec/config.yaml` point to the new page. | what-changes | The OpenSpec context and apply guidance point to the pages |
| The step that sets In progress by hand stays in this change. A later edit removes it, after an automation sets the status from the events of a pull request. | what-changes | task 3.3 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 55dc2b497cd50625ab4ee07cdc5f2ea5a69f41ac | c8f6110123933fc15f239b3cde86dcc6ca20e95ce957e22f522f0e3c92cebee0 | 14f4d890fad4 | changes-requested | 20 | 0 | 0 | 0 |  |
| 2 | plan | check | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 309d3df922115d1bac1894031142ba123513023da1caf8b1b6bf79999bc67494 | d2f8df694a19 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 867cf9a9d7b3872f87f253fab87ef3b6afd2ddfd | 48db24b2ea3871a82928a43c944acb238e44d9edef56e20a6a41a6ca75d88343 | e5884df90d64 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: The tracking audit reports a trail whose issue is not in work"],"SHALL report each running trail that names an issue whose status is not In progress and not In review."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | severity? should-fix 0.64 | pap-1: Each normal archive gives a false gap. D1 links the archive branch to the trail of an issue that is already Done, so the trail runs again and the audit of the archive step prints trail-issue-not-in-work.; ped-1: While the pull request of an archive is open, its trail runs and its issue is Done, so the audit reports the flow that D1 prescribes as the gap `trail-issue-not-in-work`. The input is in no scenario and not in `## Not covered`. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A comparison of the findings of Entire with the findings of CodeRabbit runs for five pull requests that implement a change."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | severity? should-fix 0.60 | No requirement and no read check carries the comparison with CodeRabbit. Task 3.2 asks for a part about it, but its read check states only the order of the steps and the custom agents. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"At the start of a task, a lane reads the intents of the running sessions with `entire session intents`."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | severity? should-fix 0.68 | No requirement and no read check carries the rule to read the intents of the running sessions. Task 3.5 puts the line into AGENTS.md, but it reads only openspec/config.yaml, and the read check of task 3.1 does not name it. |
| R-4 | 1 | 1 | blocker | deviates-design | drift | ["artifact",["design.md","D4: A custom agent reads its text from the checkout"],"`risk.md` holds the two risk texts that the settings of CodeRabbit hold today."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | scope? in-change 0.64 | D4 makes risk.md a third copy of the risk rules. The decision pages hold the security rules, the CodeRabbit setting repeats them and review.md summarizes the setting. No task collapses the copies, and task 4.1 forbids restating a page rule. |
| R-5 | 1 | 1 | blocker | deviates-design | drift | ["artifact",["design.md","D4: A custom agent reads its text from the checkout"],"`project-rules.md` names the pages that the code guidelines of CodeRabbit name"] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | severity? should-fix 0.69 | project-rules.md becomes a third copy of the list of rule pages, beside the CodeRabbit setting and the 'Code guidelines' table. The page's upkeep rule names only those two, so a new rule page misses the agent. |
| R-6 | 1 | 1 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","D3: The findings step reads the current findings"],"so a stale finding names code that is gone."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | D3 rejects the count of stale findings because the agents read the new commit again. That holds only for the presets. No push starts a custom agent, so a push that touches the code of its High finding drops the finding with no fix and no new read. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The draft names the issue, and the ready point links it"],"The page \\"Review and merge\\" states the one rule that the test gives."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | pap-5: D2 puts the rule for the issue line of a draft only on the page Review and merge. At head, the apply guidance, AGENTS.md and the OpenSpec page also say to write Closes. If the workflow acts on a draft, they still tell the lane to write the line that sets In review too early.; pfi-5: D2 puts the rule for the body line of a draft on review.md, while openspec.md holds the Closes/Part of rule. In the 'Part of' outcome openspec.md and the apply guidance still say Closes. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The tracking audit reports trails that it cannot read"],"SHALL use `gh/mu-portal` where the variable is not set"] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | The requirement gives a default for an unset `MU_ENTIRE_PROJECT`, and each run without the variable depends on it, but the one test of the variable sets it. A wrong default passes each planned test. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I2: A trail that names no issue causes no line, whatever its phase and its intent."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | I2 holds for every intent, but its test has only a full line in another form. No test passes an empty or a null intent, where a read of the first line can crash the audit and hide each other gap. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: The tracking audit reports a trail whose issue is not in work"],"A trail runs while its phase is not `complete` and not `closed`"] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | The rule for a running trail has two end phases and serves three lines, but the one test of it uses `complete` and the first line. Code that counts `closed` as running, or that reports a finished trail of a Done issue, passes each planned test. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: A failure to read the trails never hides a gap of another check."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | The test of I3 asserts only `open-but-done`, a gap that the audit finds before it reads the trails. The checks of the change folders run after that read, so an early return at a failed read hides their gaps and the test still passes. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Risks / Trade-offs"],"The reader fails with `trails-not-read`, and the other checks still run."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | The design promises `trails-not-read` when Entire changes the JSON of the list, but D6 gives a reason only for output that is no JSON. Valid JSON with a missing or renamed key either crashes the audit or reads as no trails. |
| R-13 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The tracking audit reports trails that it cannot read"],"IF the command that lists the trails fails, or its output is no JSON, THEN the audit SHALL report one line that starts with `trails-not-read`"] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | Two failure inputs of the reader have no test: a command that succeeds and prints no JSON, and a command that fails with an empty standard error. The second has no last line to read, so the audit can crash and report nothing. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The audit gets one pure function and one reader"],"follows `nextPageToken` until no token comes"] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | No planned test gives the reader a second page. Each pull request gets a trail, so the list passes the limit of 100 soon, and a reader that stops at page one reports each issue whose trail is on page two as a false gap. |
| R-15 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: The audit changes nothing in Entire. Its only call of `entire` is `trail list`."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | I1 says that `trail list` is the only call of `entire`, but its test asserts only that the arguments `trail` and `list` were recorded. An audit that also runs `entire trail update` passes that test. |
| R-16 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D6: The audit gets one pure function and one reader"],"Their tests put a stand-in for `gh` and one for `entire` in a folder at the start of `PATH`"] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | The planned setup puts the stand-ins at the start of `PATH`. For the scenario with no command `entire`, the rest of `PATH` still holds the real one on a machine that has Entire, so the test calls the live service and fails there. |
| R-17 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The findings step reads the current findings"],"The lane compares each finding with the code and treats its text as a claim, as for a finding of CodeRabbit."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | D3 states again the finding procedure of review.md (compare, treat as a claim, one question to the owner), and D7 puts the findings step on the new page with no link to that procedure. |
| R-18 | 1 | 1 | should-fix | deviates-design | drift | ["artifact",["design.md","D7: Where each rule lives"],"One line that asks for `entire session intents` at the start of a task, and one pointer to the new page"] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | scope? in-change 0.84 | D7 states the session-intents rule both in AGENTS.md and on the new page, against I4 and the Context statement that AGENTS.md only points. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","Impact"],"`.entire/agents/`: the two texts of the custom agents."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | severity? should-fix 0.73 | The proposal puts the two texts of the custom agents in .entire/agents/, but D4 and task 4.1 write them to .agents/review/. |
| R-20 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","4. The custom agents and the gates"],"Make sure that neither file states a rule that a page already states."] | fixed | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | Task 4.1 cannot pass as D4 states the file. D4 copies the two risk texts of CodeRabbit into risk.md, and the security text repeats rules of three decision pages, but the task asks that neither file states a rule of a page. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/entire-workflow/.openspec.yaml | 8064381a3f56d6005127e800a27dc07b7459b328 |  |
| openspec/changes/entire-workflow/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/entire-workflow/design.md | 79ec98650d3c32e82015432ddadfc085dfd567e9 |  |
| openspec/changes/entire-workflow/explore.md | fb67b8033af2fb114265862f1d6a565583a7b5fc |  |
| openspec/changes/entire-workflow/proposal.md | 1023e315f44710319835397c6f9afca43c634c03 |  |
| openspec/changes/entire-workflow/specs/developer-workflow/spec.md | 4de9bf8345e7443c1f085d8178e0c7ada6ad5317 |  |
| openspec/changes/entire-workflow/tasks.md | sha256:d9e4ae4e9d9f6741fcfcead0162332cc3f556608cd775743290e39eb10cc262a |  |
