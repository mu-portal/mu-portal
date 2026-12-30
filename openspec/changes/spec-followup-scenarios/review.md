---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-30T16:06:51+00:00
head: e91b7b0a70a6949558b2a455ea554b6e39f2eb84
round: 1
next_id: 5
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
| Your task is one OpenSpec change that brings those requirements and scenarios in line with what `mu` does. | goal | A call that the server cannot finish exits with status 1; The filter shows the matches in one ranked list; CI runs the tasks; A reload applies changed scripts to the open session |
| `world-editing`: add the scenario of an add that cannot read the configuration directory again (#303). | what-changes | A call that the server cannot finish exits with status 1 |
| `entry-view`: give the scenario "Case does not matter" a title that says what it shows (#706). **BREAKING** for the spec only: the requirement "The filter ranks the entries that match" is removed and added under a new name. | what-changes | The filter shows the matches in one ranked list |
| `developer-workflow`: add the scenario of the CI run of the tests with a slow connect (#457). | what-changes | CI runs the tasks |
| `world-sessions`: the scenario of the system line after a reload turns the script watcher off (#398). | what-changes | A reload applies changed scripts to the open session |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | in-change | The scenario states a delay of 100 ms. The test that task 1.5 names checks only the step, its condition and the words of the task. The review-only statement covers only that no other step is delayed, so neither a test nor a stated review covers the 100 ms. | specs/developer-workflow/spec.md > Scenario: CI runs the tests with a slow connect — "with that feature, each connect of the server to a game takes 100 ms longer" | In D3, in Not covered and in task 1.5, say that review alone also covers the length of the delay, 100 ms, by a read of `DELAY` in crates/mu-server/src/slow_connect.rs. Update the same sentence in proposal.md. |  |  | unmet-requirement |
| R-2 | plan-edges | suggestion | in-change | The scenario says that each connect takes 100 ms longer. A connect that fails, such as a refused port, returns before the delay, so it takes no longer. | specs/developer-workflow/spec.md > Scenario: CI runs the tests with a slow connect — "each connect of the server to a game takes 100 ms longer" | Write `each connect of the server to a game that succeeds takes 100 ms longer`, or list the failed connect under Not covered. A new spec text needs the yes of the owner. |  | severity? should-fix 0.67 |  |
| R-3 | plan-edges | suggestion | beyond-scope | The requirement says that the match ignores case with no uppercase letter in the filter. No scenario of it types a lowercase filter against an entry text with an uppercase letter, and Not covered does not list this. The new title makes clear that the scenario shows only the other half of the rule. | specs/entry-view/spec.md > Requirement: The filter shows the matches in one ranked list — "The match SHALL ignore case, unless the filter holds an uppercase letter."; scope basis: design.md > Goals / Non-Goals — "a change of a scenario that issue #1130 does not name" | List it under Not covered with the reason that the capability text-match has the scenario `No uppercase letter`, or plan a follow-up scenario that types `ic lines` in the palette. |  | severity? should-fix 0.60 |  |
| R-4 | plan-edges | suggestion | beyond-scope | The requirement has two causes for status 1. Both scenarios show the second read that fails. No scenario shows an add whose world the server cannot apply, and Not covered does not list it. | specs/world-editing/spec.md > Requirement: A call that the server cannot finish exits with status 1 — "the server could not apply the world or could not read the configuration directory again"; scope basis: design.md > Goals / Non-Goals — "a change of a scenario that issue #1130 does not name" | List the add whose files do not resolve after the write under Not covered, with the reason that issue #1130 does not name it. |  |  |  |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-3 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/mu-portal/mu-portal/issues/1135 |
| R-4 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/mu-portal/mu-portal/issues/1135 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e91b7b0a70a6949558b2a455ea554b6e39f2eb84 | 6bd6f22ee6c6dea3160a232f73bb06972ee1fe27a166182745fd8f57781e13ee | bde7ed4a23bb | approve-with-notes | 4 | 0 | 0 | 0 |  |

## Judge

judge: 8 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The issues #1130, #303, #706, #457 and #398 were not readable with the tools of this review. The map uses the four items of the proposal as the content of the goal.
- plan-approach: The proposal says that the entry-view requirement comes back with the same text. The requirement statement is the same, but the steps of the retitled scenario are also new: the empty filter, the entry editor-undo and the four presses of Backspace.
- plan-approach: The proposal names only the watcher for the world-sessions scenario. The delta also adds the send of `hi`, the line `hi?` and the words `exactly one`. The test a_reload_that_swaps_the_scripts_records_a_system_line proves each of them.
- plan-approach: D3 says that the owner agreed to review alone for the delay sentence. No artifact of the change records that answer.
- plan-approach: crates/mu-server/src/slow_connect.rs waits only after a connect that works. A connect that fails returns with no delay, and the scenario says `each connect of the server to a game`.
- plan-edges: I1: An add or a remove that changed the files and cannot read the directory again exits with status 1 \| enforced at crates/mu-server/src/store/worlds.rs, apply_added and the remove \| boundary test an_add_that_cannot_read_the_directory_again and a_remove_that_cannot_read_the_directory_again
- plan-edges: I2: A filter with an uppercase letter reads case \| enforced at crates/mu-model/src/rank.rs, rank_words \| boundary test case_does_not_matter, which task 1.2 renames
- plan-edges: I3: A swap of the scripts records exactly one system line, and a reload with no swap records none \| enforced at crates/mu-core/src/session.rs, on_hooks \| boundary test a_reload_that_swaps_the_scripts_records_a_system_line and the two tests of no system line
- plan-edges: I4: The slow-connect task runs in the job rust only on ubuntu-latest \| enforced at .github/workflows/ci.yml \| boundary test ci_runs_the_tests_with_a_slow_connect
- plan-edges: I5: The feature slow-connect delays only the connect step \| enforced at crates/mu-server/src/host.rs, connect_step \| boundary test none: review alone, as D3 and Not covered say
- plan-edges: The test support turns the watcher off with MU_SCRIPT_WATCH=off, and the scenario uses --script-watch off. Both set the same option in crates/mu-cli/src/server.rs.
- plan-edges: The scenario `A filter in the help` says that no row holds `Worlds` alone. A heading row starts with a rule and holds the name inside it, so the THEN also holds with headings in the list. The test a_filter_in_the_help checks the stronger fact that no row holds a rule. Issue #1130 does not name this scenario.
- plan-edges: The filters of tasks 1.2 and 1.3 join two test names with a plus sign. Check in the output that two tests ran, because a run of one test could hide a name that does not exist. This is not checked against nextest.
- plan-edges: No enforcement script applies to this change, so no script was run. No test was run.
- plan-edges: The deltas drop no scenario and no statement of the four requirements. Compared with openspec/specs/ line by line.
- plan-fit: `## Reuse` holds `None.`: the change adds no component. It changes spec text and renames one test in `crates/mu-tui/tests/update.rs`.
- plan-fit: Searches of `openspec/specs/` and `crates/` found no second copy of the added scenarios and no test that already has the new name.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/developer-workflow/spec.md","Scenario: CI runs the tests with a slow connect"],"with that feature, each connect of the server to a game takes 100 ms longer"] | fixed | cf1e84f593e2a1bde60a2cbd61393c7941aac15c | 1 |  |  | The scenario states a delay of 100 ms. The test that task 1.5 names checks only the step, its condition and the words of the task. The review-only statement covers only that no other step is delayed, so neither a test nor a stated review covers the 100 ms. |
| R-2 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/developer-workflow/spec.md","Scenario: CI runs the tests with a slow connect"],"each connect of the server to a game takes 100 ms longer"] | fixed | c263000a896cc97bf7a3e846814a405800abf31e | 1 |  | severity? should-fix 0.67 | The scenario says that each connect takes 100 ms longer. A connect that fails, such as a refused port, returns before the delay, so it takes no longer. |
| R-3 | 1 | 1 | suggestion | beyond-scope |  | ["artifact",["specs/entry-view/spec.md","Requirement: The filter shows the matches in one ranked list"],"The match SHALL ignore case, unless the filter holds an uppercase letter."] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/1135; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.60 | The requirement says that the match ignores case with no uppercase letter in the filter. No scenario of it types a lowercase filter against an entry text with an uppercase letter, and Not covered does not list this. The new title makes clear that the scenario shows only the other half of the rule. |
| R-4 | 1 | 1 | suggestion | beyond-scope |  | ["artifact",["specs/world-editing/spec.md","Requirement: A call that the server cannot finish exits with status 1"],"the server could not apply the world or could not read the configuration directory again"] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/1135; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The requirement has two causes for status 1. Both scenarios show the second read that fails. No scenario shows an add whose world the server cannot apply, and Not covered does not list it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/spec-followup-scenarios/.openspec.yaml | cebb17cca70ea5214c9e06a74bc5adb3891a4bd8 |  |
| openspec/changes/spec-followup-scenarios/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/spec-followup-scenarios/design.md | 6856dc45687054ffb3ce10ffb6217879836a8134 |  |
| openspec/changes/spec-followup-scenarios/explore.md | 79d1a835c8f8b5ad02ac23e50081269d7b34dd98 |  |
| openspec/changes/spec-followup-scenarios/proposal.md | 54987c8bc342a820ac87260de988b89caa7e67ac |  |
| openspec/changes/spec-followup-scenarios/specs/developer-workflow/spec.md | eacf46e12c63791113c3c0c15b052d6e05d67dde |  |
| openspec/changes/spec-followup-scenarios/specs/entry-view/spec.md | f1b8d1f16ce946dc12717714f9f9d34e409e020c |  |
| openspec/changes/spec-followup-scenarios/specs/world-editing/spec.md | df24ca5689b4a4e8b59907b8d179d4e17841470d |  |
| openspec/changes/spec-followup-scenarios/specs/world-sessions/spec.md | 137db2f1e288f59e949a62e94bfc714d14292af8 |  |
| openspec/changes/spec-followup-scenarios/tasks.md | sha256:3fb1a729e42ba938bf98ccb41357b42bead3683548cd4df8180fee46fe3d58bd |  |
