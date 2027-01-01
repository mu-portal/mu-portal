---
verdict: changes-requested
phase: implementation
reviewed_at: 2027-01-01T21:52:36+00:00
head: 96ed50fb154c53058932891f85cf47f9c1a746a9
round: 4
next_id: 23
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-21 | verify | blocker | in-change | The MODIFIED requirement says that the context calls the client core planned. At head the context calls only the Mac app planned, and it says that the crate mu-model holds the screen rules of the client core. The client core is partly built, so the delta writes a false sentence into the spec again at the archive. | specs/developer-workflow/spec.md > Requirement: The OpenSpec context and apply guidance point to the pages — "and that the Mac app and the client core are planned" | Change the sentence of the delta spec, not the context: say that one server serves several surfaces, that the crate mu-model holds the screen rules of the client core, and that the Mac app is planned. The three scenarios can stay as they are. |  |  | unmet-requirement |
| R-22 | verify | blocker | in-change | the requirement 'The OpenSpec context and apply guidance point to the pages' is PARTIAL: The requirement says that the context SHALL say 'that the Mac app and the client core are planned'. The context at head says it of the Mac app only, and it says that the crate mu-model holds the screen rules of the client core. The sentence of the spec is out of date, not the context. The rest of the sentence and the THEN of each scenario hold by a read. Separately, no run asserts the texts of the three scenarios: run 3 only loads and prints the configuration, and task 3.5 leaves the new scenario to review alone. | review > requirement — "The OpenSpec context and apply guidance point to the pages" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-22 | blocker | accepted | The operator chose review alone for the configuration rules and the pages, because a test of their words checks wording, not behavior, and the project context forbids tests of page prose. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 55dc2b497cd50625ab4ee07cdc5f2ea5a69f41ac | c8f6110123933fc15f239b3cde86dcc6ca20e95ce957e22f522f0e3c92cebee0 | 14f4d890fad4 | changes-requested | 20 | 0 | 0 | 0 |  |
| 2 | plan | check | 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 309d3df922115d1bac1894031142ba123513023da1caf8b1b6bf79999bc67494 | d2f8df694a19 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 867cf9a9d7b3872f87f253fab87ef3b6afd2ddfd | 48db24b2ea3871a82928a43c944acb238e44d9edef56e20a6a41a6ca75d88343 | e5884df90d64 | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | 96ed50fb154c53058932891f85cf47f9c1a746a9 | 06cf906bbe969b85c1f56a3ac4fdaf38b73ffb5df679bbcf41f710c5a000918e | e5884df90d64 | changes-requested | 2 | 0 | 0 | 20 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The OpenSpec context and apply guidance point to the pages | PARTIAL | openspec/config.yaml:11 — "Direction: one server serves several surfaces."; openspec/config.yaml:16 — "screen rules of the client core, which the surfaces share, with no"; openspec/config.yaml:19 — "`docs/src/content/docs/architecture/target.mdx` shows the target"; openspec/config.yaml:22 — "Safety: the page `docs/src/content/docs/contributing/stored-data.md` owns"; openspec/config.yaml:145 — "The issue of the change has the label `kind:change` and is a sub-issue"; openspec/config.yaml:147 — "If a user can see the change, add a change note with `changie new`, as"; openspec/config.yaml:150 — "Entire, as the page contributing/entire states. Entire opens the pull" | The requirement says that the context SHALL say 'that the Mac app and the client core are planned'. The context at head says it of the Mac app only, and it says that the crate mu-model holds the screen rules of the client core. The sentence of the spec is out of date, not the context. The rest of the sentence and the THEN of each scenario hold by a read. Separately, no run asserts the texts of the three scenarios: run 3 only loads and prints the configuration, and task 3.5 leaves the new scenario to review alone. | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The context names the direction and the safety page | [{"command":"openspec instructions apply --change entire-workflow --json"}] | partial | pass | 4 |
| The apply guidance names the note and the plan | [{"command":"openspec instructions apply --change entire-workflow --json"}] | partial | pass | 4 |
| The apply guidance names the page for Entire | [{"command":"openspec instructions apply --change entire-workflow --json"}] | partial | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `gh pr view change-entire-workflow --json isDraft,title,closingIssuesReferences` (round 4)
- exit 0: `gh issue view 1252 --json projectItems` (round 4)
- exit 0: `openspec instructions apply --change entire-workflow --json` (round 4)
- exit 0: `mise run docs:check` (round 4)
- exit 0: `entire api --to cell /api/v1/gh/mu-portal/agents` (round 4)
- exit 0: `entire api --to cell /api/v1/trails/gh/mu-portal/mu-portal/gates` (round 4)
- exit 0: `entire trail finding list --freshness any --status any` (round 4)
- exit 0: `gh issue list --search "Entire in:title" --state open --json number,title,labels` (round 4)
- exit 0: `mise run lint:specs` (round 4)

## Dropped

None.

## Lens notes

- verify: Each text that the three scenarios name is in openspec/config.yaml at head. The only broken part of the requirement is the clause about the client core in ver-1.
- verify: No test asserts the three scenarios, and the rules of the project forbid a test that checks only the text of a file. After the fix of ver-1, the grade rule still gives PARTIAL for the missing assertion. The operator must decide whether review alone is enough here, as task 3.5 says. This is no request for a test of the text.
- verify: The read checks of tasks 3.1, 3.2, 3.3, 3.4, 3.5 and 4.1 hold at head.
- verify: The diff adds or changes no test and no wait, so the test categories and the wait check have nothing to read.
- verify: verification-runs.txt holds exit codes only. So this review did not see the values of the agents, the gates, the trail findings or the issues of tasks 4.2, 4.3, 4.4 and 5.1, and it did not compare the table of the gates with the live settings.
- verify: design.md D4 contradicts itself: one paragraph says that both agents ran and read their files, and the last paragraph still says that no check shows this yet.
- verify: contributing/review.md limits the consent in advance for a push to findings of CodeRabbit. contributing/entire.md links to that part and tells the lane to push the fix of a finding of Entire. Neither page says whether a push for a finding of Entire needs a question while the label review-ready is on.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: The tracking audit reports a trail whose issue is not in work"],"SHALL report each running trail that names an issue whose status is not In progress and not In review."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | severity? should-fix 0.64 | pap-1: Each normal archive gives a false gap. D1 links the archive branch to the trail of an issue that is already Done, so the trail runs again and the audit of the archive step prints trail-issue-not-in-work.; ped-1: While the pull request of an archive is open, its trail runs and its issue is Done, so the audit reports the flow that D1 prescribes as the gap `trail-issue-not-in-work`. The input is in no scenario and not in `## Not covered`. |
| R-2 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A comparison of the findings of Entire with the findings of CodeRabbit runs for five pull requests that implement a change."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | severity? should-fix 0.60 | No requirement and no read check carries the comparison with CodeRabbit. Task 3.2 asks for a part about it, but its read check states only the order of the steps and the custom agents. |
| R-3 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"At the start of a task, a lane reads the intents of the running sessions with `entire session intents`."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | severity? should-fix 0.68 | No requirement and no read check carries the rule to read the intents of the running sessions. Task 3.5 puts the line into AGENTS.md, but it reads only openspec/config.yaml, and the read check of task 3.1 does not name it. |
| R-4 | 1 | 4 | blocker | deviates-design | drift | ["artifact",["design.md","D4: A custom agent reads its text from the checkout"],"`risk.md` holds the two risk texts that the settings of CodeRabbit hold today."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | scope? in-change 0.64 | D4 makes risk.md a third copy of the risk rules. The decision pages hold the security rules, the CodeRabbit setting repeats them and review.md summarizes the setting. No task collapses the copies, and task 4.1 forbids restating a page rule. |
| R-5 | 1 | 4 | blocker | deviates-design | drift | ["artifact",["design.md","D4: A custom agent reads its text from the checkout"],"`project-rules.md` names the pages that the code guidelines of CodeRabbit name"] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | severity? should-fix 0.69 | project-rules.md becomes a third copy of the list of rule pages, beside the CodeRabbit setting and the 'Code guidelines' table. The page's upkeep rule names only those two, so a new rule page misses the agent. |
| R-6 | 1 | 4 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","D3: The findings step reads the current findings"],"so a stale finding names code that is gone."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | D3 rejects the count of stale findings because the agents read the new commit again. That holds only for the presets. No push starts a custom agent, so a push that touches the code of its High finding drops the finding with no fix and no new read. |
| R-7 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The draft names the issue, and the ready point links it"],"The page \\"Review and merge\\" states the one rule that the test gives."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | pap-5: D2 puts the rule for the issue line of a draft only on the page Review and merge. At head, the apply guidance, AGENTS.md and the OpenSpec page also say to write Closes. If the workflow acts on a draft, they still tell the lane to write the line that sets In review too early.; pfi-5: D2 puts the rule for the body line of a draft on review.md, while openspec.md holds the Closes/Part of rule. In the 'Part of' outcome openspec.md and the apply guidance still say Closes. |
| R-8 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The tracking audit reports trails that it cannot read"],"SHALL use `gh/mu-portal` where the variable is not set"] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | The requirement gives a default for an unset `MU_ENTIRE_PROJECT`, and each run without the variable depends on it, but the one test of the variable sets it. A wrong default passes each planned test. |
| R-9 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I2: A trail that names no issue causes no line, whatever its phase and its intent."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | I2 holds for every intent, but its test has only a full line in another form. No test passes an empty or a null intent, where a read of the first line can crash the audit and hide each other gap. |
| R-10 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/developer-workflow/spec.md","Requirement: The tracking audit reports a trail whose issue is not in work"],"A trail runs while its phase is not `complete` and not `closed`"] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | The rule for a running trail has two end phases and serves three lines, but the one test of it uses `complete` and the first line. Code that counts `closed` as running, or that reports a finished trail of a Done issue, passes each planned test. |
| R-11 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: A failure to read the trails never hides a gap of another check."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | The test of I3 asserts only `open-but-done`, a gap that the audit finds before it reads the trails. The checks of the change folders run after that read, so an early return at a failed read hides their gaps and the test still passes. |
| R-12 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Risks / Trade-offs"],"The reader fails with `trails-not-read`, and the other checks still run."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | The design promises `trails-not-read` when Entire changes the JSON of the list, but D6 gives a reason only for output that is no JSON. Valid JSON with a missing or renamed key either crashes the audit or reads as no trails. |
| R-13 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The tracking audit reports trails that it cannot read"],"IF the command that lists the trails fails, or its output is no JSON, THEN the audit SHALL report one line that starts with `trails-not-read`"] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | Two failure inputs of the reader have no test: a command that succeeds and prints no JSON, and a command that fails with an empty standard error. The second has no last line to read, so the audit can crash and report nothing. |
| R-14 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The audit gets one pure function and one reader"],"follows `nextPageToken` until no token comes"] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | No planned test gives the reader a second page. Each pull request gets a trail, so the list passes the limit of 100 soon, and a reader that stops at page one reports each issue whose trail is on page two as a false gap. |
| R-15 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: The audit changes nothing in Entire. Its only call of `entire` is `trail list`."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | I1 says that `trail list` is the only call of `entire`, but its test asserts only that the arguments `trail` and `list` were recorded. An audit that also runs `entire trail update` passes that test. |
| R-16 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","D6: The audit gets one pure function and one reader"],"Their tests put a stand-in for `gh` and one for `entire` in a folder at the start of `PATH`"] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | The planned setup puts the stand-ins at the start of `PATH`. For the scenario with no command `entire`, the rest of `PATH` still holds the real one on a machine that has Entire, so the test calls the live service and fails there. |
| R-17 | 1 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D3: The findings step reads the current findings"],"The lane compares each finding with the code and treats its text as a claim, as for a finding of CodeRabbit."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | D3 states again the finding procedure of review.md (compare, treat as a claim, one question to the owner), and D7 puts the findings step on the new page with no link to that procedure. |
| R-18 | 1 | 4 | should-fix | deviates-design | drift | ["artifact",["design.md","D7: Where each rule lives"],"One line that asks for `entire session intents` at the start of a task, and one pointer to the new page"] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | scope? in-change 0.84 | D7 states the session-intents rule both in AGENTS.md and on the new page, against I4 and the Context statement that AGENTS.md only points. |
| R-19 | 1 | 4 | suggestion | in-change |  | ["artifact",["proposal.md","Impact"],"`.entire/agents/`: the two texts of the custom agents."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  | severity? should-fix 0.73 | The proposal puts the two texts of the custom agents in .entire/agents/, but D4 and task 4.1 write them to .agents/review/. |
| R-20 | 1 | 4 | suggestion | in-change |  | ["artifact",["tasks.md","4. The custom agents and the gates"],"Make sure that neither file states a rule that a page already states."] | resolved | resolved in round 4 from fixed 40c7cf1e0c571811aaff02007111474d1a29fbf3 | 1 |  |  | Task 4.1 cannot pass as D4 states the file. D4 copies the two risk texts of CodeRabbit into risk.md, and the security text repeats rules of three decision pages, but the task asks that neither file states a rule of a page. |
| R-21 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Requirement: The OpenSpec context and apply guidance point to the pages"],"and that the Mac app and the client core are planned"] | fixed | 442336d1f2bca500b46d48ef287693956289b7ae | 4 |  |  | The MODIFIED requirement says that the context calls the client core planned. At head the context calls only the Mac app planned, and it says that the crate mu-model holds the screen rules of the client core. The client core is partly built, so the delta writes a false sentence into the spec again at the archive. |
| R-22 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The OpenSpec context and apply guidance point to the pages"] | accepted | ticket: none; reason: The operator chose review alone for the configuration rules and the pages, because a test of their words checks wording, not behavior, and the project context forbids tests of page prose. |  | operator override |  | the requirement 'The OpenSpec context and apply guidance point to the pages' is PARTIAL: The requirement says that the context SHALL say 'that the Mac app and the client core are planned'. The context at head says it of the Mac app only, and it says that the crate mu-model holds the screen rules of the client core. The sentence of the spec is out of date, not the context. The rest of the sentence and the THEN of each scenario hold by a read. Separately, no run asserts the texts of the three scenarios: run 3 only loads and prints the configuration, and task 3.5 leaves the new scenario to review alone. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .agents/review/project-rules.md | f8adaf70a26a50e33765a0af84dd442c7c0e3a0f | sha256:22a94afa1959894896ecd923ee8ee8b35aa665d8c8d5d449562cefb84b51381e |
| .agents/review/risk.md | ce3b7ab4372b64a2aec6f58362c0d68627f99746 | sha256:de0ccbcba3ed36d3a6341d5bde17e760ceadca0bd874ec1cf016c042d781282a |
| AGENTS.md | 9a63074f6ae59374d9c0e1d0d90033caaaca2574 | sha256:51209779a81e31a7a5f574261c902fae02e34b4c5b97860f32ec152c22201fcc |
| docs/src/content/docs/contributing/entire.md | 55c45e064c07a3506b0cf3a421f6a49cbd53c580 | sha256:173ee52f63e92cdb83d424dc1db76485005bd4610b667da627957a594ea40b97 |
| docs/src/content/docs/contributing/openspec.md | c1a2bc75c8aaa68356a0af52f76ecb00b2eba6e1 | sha256:9a85b89456451498436299e4432515363ff51305bcb786022ebb2da331b41d32 |
| docs/src/content/docs/contributing/review.md | 01df0f38e467674c8b5a051dc572df7f3427265a | sha256:6d2465e023a3201a0006b59a538aa13bb6c4aa5989bab33274254f2f88caeed9 |
| docs/src/content/docs/decisions/entire.md | 9c139276debd1c3b25fbb5b98b5d872e0fdf4da7 | sha256:4473cbae56ae0fda91b2e6a83c7d02e25eff02f58a439a3a5d8ab8aaafc27430 |
| openspec/changes/entire-workflow/.openspec.yaml | 8064381a3f56d6005127e800a27dc07b7459b328 |  |
| openspec/changes/entire-workflow/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/entire-workflow/design.md | 1e9cd5b03efb109a2a49ffafc77420fc24b6db2e |  |
| openspec/changes/entire-workflow/explore.md | fb67b8033af2fb114265862f1d6a565583a7b5fc |  |
| openspec/changes/entire-workflow/proposal.md | 5408540ab4349000c8ac902514e26bc70dfc803e |  |
| openspec/changes/entire-workflow/specs/developer-workflow/spec.md | 4de9bf8345e7443c1f085d8178e0c7ada6ad5317 |  |
| openspec/changes/entire-workflow/tasks.md | sha256:24c56ea3a48c403b16ccfc1d3e12decd46507b9300b5073191b502a7b36a017c |  |
| openspec/config.yaml | 69a03a98a0dd23ee3597ed120b39c49333b3c372 | sha256:cb4d5696a2ccb028e10632d9ec90dca0cb272de94f89333d4027b30dc66bc3cf |
| openspec/review.json | absent |  |

## Plan review (2027-01-01)

Verdict approve at head 867cf9a9d7b3872f87f253fab87ef3b6afd2ddfd.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
