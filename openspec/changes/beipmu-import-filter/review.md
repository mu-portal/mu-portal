---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-14T16:02:52+00:00
head: 378bf9ceddf21e9b2dcddd7283e455d2992a722e
round: 1
next_id: 14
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

- osr-plan-edges: Does an include pattern count as matching a world when that world is then excluded, and does an exclude pattern count when it matches only worlds that no include pattern keeps? This decides the no-match warning of D3.

## Intent

| item | source | requirements |
|---|---|---|
| Allow a filter by regex against world and/or character name, either include or exclude, where exclude wins if both are in use | goal | A filter chooses the worlds by their id |
| Match the ids | goal | A filter chooses the worlds by their id |
| Give the reason of each warning about a login or an anti-idle line | goal | The login comes from the connect string; The import takes the connection settings |
| Print the character set of each world in the preview | goal | A dry run writes nothing |
| say how the import handles names that give the same id | goal | none |
| Two new flags, `--include <REGEX>` and `--exclude <REGEX>`, choose the worlds to import by their id. Each flag can be given more than once. `--exclude` wins. | what-changes | A filter chooses the worlds by their id |
| The warning of a world with no login names its reason. The warning of an anti-idle line that is not imported names its reason. No warning shows a value of the file. | what-changes | The login comes from the connect string; The import takes the connection settings |
| Each preview line of `--dry-run` prints the character set, also `iso-8859-1`. | what-changes | A dry run writes nothing |
| The configuration guide says how two names that give the same id are numbered. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The ask to say how names that give the same id are handled, and the What Changes item for the configuration guide, are carried by no requirement of the delta spec. Only task 3.1 does this work, and no requirement or scenario says what the guide must state. | .openspec.yaml > goal — "say how the import handles names that give the same id" | Add a requirement to specs/world-import/spec.md with a scenario saying that the import section of the configuration guide explains how a second equal name gets `-2`, and that review covers it. Map it to a decision, and name it in the Covers line of task 3.1. |  | severity? should-fix 0.80 | unmet-requirement |
| R-2 | plan-approach,plan-edges | blocker | in-change | pap-2: The THEN of the scenario cannot hold under the requirement. `Beta MUSH` gives the game id `beta-mush`, so `--exclude beta/` matches no id, and `beta-mush/bryn` still matches `--include /bryn$`. The import would add `beta-mush/bryn` and warn that `beta/` matches no world.; ped-1: The exclude pattern beta/ matches no planned id, since the game part is beta-mush, so beta-mush/bryn passes /bryn$ and the THEN cannot hold for a correct filter. | specs/world-import/spec.md > Scenario: Include and exclude — "and the user gives `--include ^alpha --include /bryn$ --exclude beta/`" | pap-2: Change the exclude pattern of the scenario to one that matches `beta-mush/bryn`, such as `--exclude ^beta` or `--exclude beta-mush/`.; ped-1: Change the exclude to `--exclude beta-mush/` (or `^beta`) so that it and /bryn$ both match beta-mush/bryn, and plan include_and_exclude_choose_the_worlds in crates/mu-cli/tests/world_import.rs to assert stdout equals exactly the two added lines and stderr has no no-match warning for the exclude. |  | severity? should-fix 0.77 | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | The THEN checks only stderr, but the exists line of a world goes to stdout, so a build that prints `exists, not changed` for a left-out world passes. | specs/world-import/spec.md > Scenario: A world that is left out — "stderr names neither world, and no certificate check reaches their game" | In a_world_that_is_left_out_is_not_named, assert that stdout holds neither excluded id (no `exists, not changed` line), besides stderr, and say stdout in the THEN of the scenario. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | Task 2.1 names a_world_that_is_left_out_is_not_named but no step that proves no certificate check reaches the game of a left-out world. | tasks.md > 2. The command — "`a_world_that_is_left_out_is_not_named`, `a_bad_pattern_stops_before_the_file`" | Build the excluded world with the tls_game helper of crates/mu-cli/tests/world_import.rs on a game with no kept world and a self-signed certificate, give input y, and assert stderr has no `Type y or yes` and no fingerprint, and that games/<game>.toml does not exist. |  |  | unmet-requirement |
| R-5 | plan-edges | should-fix | in-change | D3 prints `<n> worlds` for every n, so n=1 gives `1 worlds`; the scenarios test only n=1 and a substring `1 world` passes on the plural. | design.md > D3: The filter runs on the plan, after the ids — "then prints `left out by the filter: <n> worlds` when n is over 0" | State `1 world` and `<n> worlds` in D3; in an_excluded_world_is_not_added assert the whole line `left out by the filter: 1 world` ends the line, add a case with 2 left out asserting `2 worlds`, and assert the line is absent in a_pattern_that_matches_nothing_warns (n=0). |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | D2 leaves a world out when a match fails at run time, and no task tests a match past the backtrack limit, so a build that keeps the world passes. | design.md > D2: The patterns use the regex rules of the rules, with no regard to case — "A match that fails at run time, such as one past the backtrack limit, leaves the world out, and the warning names the pa" | Add a unit test a_pattern_past_the_backtrack_limit_leaves_the_world_out to task 1.1: Filter with exclude (and include) `^.*/(a\|aa)+\\1b` on an id whose character part is 40 `a`; assert keeps is false and the outcome names the pattern. It runs under the 1.1 filter `test(pattern)`. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | The THEN says the command fails before it reads the file; a test with a readable file also passes when the file is read first. | specs/world-import/spec.md > Scenario: A bad pattern — "the command fails before it reads the file, and stderr names `--exclude`" | In a_bad_pattern_stops_before_the_file pass a file path that does not exist, and assert a failing exit, stderr naming `--exclude`, and stderr without the read error of the path. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | Only a bad --exclude is tested, so a build that names --exclude for a bad --include pattern passes. | design.md > D3: The filter runs on the plan, after the ids — "A pattern that does not compile fails the command with the flag and the error of the regex, and with no text of the file" | Add to a_bad_pattern_stops_before_the_file a case `--include '('` asserting stderr names `--include` and not `--exclude`, and the reverse; or test it on Filter::new in task 1.1. |  |  | false-test |
| R-9 | plan-edges | should-fix | in-change | D4 makes the first failing check give the reason, but each planned reason test has one failing check, so any order passes. | design.md > D4: Each note of no login and no anti-idle line carries its reason — "The checks run in the order of the table, and the first that fails gives the reason." | In each_anti_idle_note_names_its_reason add IdleString with a line break and IdleTimeout=1441 (expects more than one line) and IdleString holding the password with IdleTimeout=1441 (expects holds the password); in each_no_login_names_its_reason add a Connect of `connect %NAME% %PASSWORD%` then `hello` with no Password (expects no stored password). |  |  | wrong-behaviour |
| R-10 | plan-edges | should-fix | in-change | The D4 table names an empty IdleString but not an absent one, which an existing test already exercises, and no planned test fixes its reason. | design.md > D4: Each note of no login and no anti-idle line carries its reason — "\| no anti-idle \| `IdleString` is empty \| `it is empty` \|" | Write in D4 that an absent IdleString counts as empty, and in each_anti_idle_note_names_its_reason assert the reason `it is empty` for `IdleEnabled=true` with no IdleString. |  |  | wrong-behaviour |
| R-11 | plan-approach | suggestion | in-change | The mitigation of the risk about the trigger counts points to the proposal and to a later import, and no task does anything for it. Task 3.1 does not say that the guide states that the counts and the server notes include worlds that the filter leaves out. | design.md > Risks / Trade-offs — "The proposal states it, and a later import of rules will take the same filter." | In task 3.1, add that the guide says that the counts of triggers and the notes about a server cover the whole file, including the worlds that the filter leaves out. |  | scope? deviates-design 0.60; severity? should-fix 0.80 |  |
| R-12 | plan-edges | suggestion | in-change | A filter that leaves out every world is no scenario and not in Not covered; after retain the plan is empty, which would either warn that the file holds no world or reach the server with nothing to add. | crates/mu-cli/src/world_import.rs:74 — "if plan.worlds.is_empty() {" | State in D3 that a run whose filter leaves no world prints the count, reaches no server and exits 0, and add a binary test `a_filter_that_leaves_no_world_reaches_no_server` (exclude `.`, --server on an absent socket, assert the socket is not created). |  | severity? should-fix 0.65 |  |
| R-13 | plan-fit | suggestion | in-change | compile_folded repeats the whole RegexBuilder block of compile and differs by one flag. | design.md > D2: The patterns use the regex rules of the rules, with no regard to case — "`compile_folded`, that builds the pattern with the same backtrack limit and `case_insensitive(true)`" | Have compile and compile_folded call one private helper that takes the case flag, so the backtrack limit stays in one place. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 378bf9ceddf21e9b2dcddd7283e455d2992a722e | 694b0c48a7cdd28931bed7c4359f91251b064926522b4f018f2b4f6c0efe46ca | 8ac7ede9f16f | changes-requested | 13 | 0 | 0 | 0 |  |

## Judge

judge: 26 questions, 0.001 USD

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

- plan-approach: D2 says that a match that fails at run time leaves the world out and that 'the warning names the pattern'. But D1 gives `Filter::keeps(id)` an answer for one id, and D3 has `retain` return only the left-out count and the patterns with no match. No interface named in the design carries that warning. This is left to plan-edges and plan-fit, because no requirement states it.
- plan-approach: D3 prints `left out by the filter: <n> worlds`, which reads `1 worlds` for the count of 1 that the scenarios Exclude and A dry run use. The scenarios say 'left out 1 world'.
- plan-approach: The design does not say whether `retain` runs before the check in `run` that prints 'the file holds no world to import' (crates/mu-cli/src/world_import.rs line 74). The order decides the message when the filter leaves out every world.
- plan-approach: The goal asks for the reason of 'each warning about a login'. The proposal limits this to the no-login warning, and the Delay and Lines warnings keep their text. I judged this to fit the Why of the proposal, so it gets no finding.
- plan-approach: Checked at head: `rules::compile` (crates/mu-core/src/rules.rs line 83) sets the backtrack limit through fancy-regex RegexBuilder. fancy-regex 0.21.0 has `RegexBuilder::case_insensitive`. mu-cli has no regex dependency, and contributing/workspace.md states that mu-cli only composes, so the rejected alternative of D1 holds.
- plan-edges: I1: No warning holds a password or the text of a connect string or an anti-idle line \| enforced at the reason enum of Note in crates/mu-core/src/import/beipmu.rs \| boundary test no_output_and_no_file_holds_a_password (asserts only the password text)
- plan-edges: I2: The filter changes no id \| enforced at Plan::retain (ids built in plan before it) \| boundary test the_filter_changes_no_id; no binary test is named for the scenario The ids stay
- plan-edges: I3: A world left out reaches no server and gets no note, exists line or pin question \| enforced at run in crates/mu-cli/src/world_import.rs \| boundary test a_world_that_is_left_out_is_not_named (see ped-2, ped-3)
- plan-edges: I4: An exclude match always wins over an include match \| enforced at Filter::keeps \| boundary test the_filter_with_include_and_exclude; the binary scenario does not reach the both-match case (ped-1)
- plan-edges: I5: A pattern matches with no regard to case \| enforced at compile_folded \| boundary test the_filter_ignores_case
- plan-edges: I6: A bad pattern fails the command before the file is read and names its flag \| enforced at run \| boundary test a_bad_pattern_stops_before_the_file (ped-6, ped-7)
- plan-edges: I7: A match that fails at run time leaves the world out \| enforced at Filter::keeps \| boundary test none (ped-5)
- plan-edges: I8: The first failing check gives the reason \| enforced at Plan::login and Plan::anti_idle \| boundary test none (ped-8)
- plan-edges: I9: The left-out count prints only when n is over 0 \| enforced at run \| boundary test none for n=0, 1 and 2 (ped-4)
- plan-edges: I10: Anti-idle minutes over 1440 or no number are refused \| enforced at Plan::anti_idle \| boundary test the_anti_idle_minutes_at_the_limits (existing: -1, 0, 1440, 1441, overflow)
- plan-edges: Past 10 findings: an empty pattern (`--exclude ''`) matches every id and leaves out every world, an unlisted edge (suggestion); I2 over arbitrary names and filters is a property-candidate (suggestion) with proptest, as in crates/mu-core/src/framer.rs.
- plan-edges: fancy-regex 0.21.0 RegexBuilder has case_insensitive (src/lib.rs:1280) and backtrack_limit, so compile_folded meets no runtime rejection.
- plan-edges: Probe: edges/probe.py under the handoff directory replays the scenario ids with Python re; `beta/` matches none of alpha-mush/aria, alpha-mush/bryn, beta-mush/aria, beta-mush/bryn, and The ids stay holds.
- plan-edges: Existing behaviour: IdleTimeout=-1 is taken as 60 seconds, while the reason text says the time is not 0 to 1440 minutes; the text does not match the accepted negative values.
- plan-fit: Reuse rows checked: rules::compile exists as pub(crate) and is the only regex builder with the limit; no other filter helper found in mu-core or world_import.rs.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"say how the import handles names that give the same id"] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  | severity? should-fix 0.80 | The ask to say how names that give the same id are handled, and the What Changes item for the configuration guide, are carried by no requirement of the delta spec. Only task 3.1 does this work, and no requirement or scenario says what the guide must state. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-import/spec.md","Scenario: Include and exclude"],"and the user gives `--include ^alpha --include /bryn$ --exclude beta/`"] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  | severity? should-fix 0.77 | pap-2: The THEN of the scenario cannot hold under the requirement. `Beta MUSH` gives the game id `beta-mush`, so `--exclude beta/` matches no id, and `beta-mush/bryn` still matches `--include /bryn$`. The import would add `beta-mush/bryn` and warn that `beta/` matches no world.; ped-1: The exclude pattern beta/ matches no planned id, since the game part is beta-mush, so beta-mush/bryn passes /bryn$ and the THEN cannot hold for a correct filter. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-import/spec.md","Scenario: A world that is left out"],"stderr names neither world, and no certificate check reaches their game"] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | The THEN checks only stderr, but the exists line of a world goes to stdout, so a build that prints `exists, not changed` for a left-out world passes. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","2. The command"],"`a_world_that_is_left_out_is_not_named`, `a_bad_pattern_stops_before_the_file`"] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | Task 2.1 names a_world_that_is_left_out_is_not_named but no step that proves no certificate check reaches the game of a left-out world. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The filter runs on the plan, after the ids"],"then prints `left out by the filter: <n> worlds` when n is over 0"] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | D3 prints `<n> worlds` for every n, so n=1 gives `1 worlds`; the scenarios test only n=1 and a substring `1 world` passes on the plural. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The patterns use the regex rules of the rules, with no regard to case"],"A match that fails at run time, such as one past the backtrack limit, leaves the world out, and the warning names the pattern."] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | D2 leaves a world out when a match fails at run time, and no task tests a match past the backtrack limit, so a build that keeps the world passes. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-import/spec.md","Scenario: A bad pattern"],"the command fails before it reads the file, and stderr names `--exclude`"] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | The THEN says the command fails before it reads the file; a test with a readable file also passes when the file is read first. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The filter runs on the plan, after the ids"],"A pattern that does not compile fails the command with the flag and the error of the regex, and with no text of the file."] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | Only a bad --exclude is tested, so a build that names --exclude for a bad --include pattern passes. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: Each note of no login and no anti-idle line carries its reason"],"The checks run in the order of the table, and the first that fails gives the reason."] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | D4 makes the first failing check give the reason, but each planned reason test has one failing check, so any order passes. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: Each note of no login and no anti-idle line carries its reason"],"\| no anti-idle \| `IdleString` is empty \| `it is empty` \|"] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | The D4 table names an empty IdleString but not an absent one, which an existing test already exercises, and no planned test fixes its reason. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The proposal states it, and a later import of rules will take the same filter."] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  | scope? deviates-design 0.60; severity? should-fix 0.80 | The mitigation of the risk about the trigger counts points to the proposal and to a later import, and no task does anything for it. Task 3.1 does not say that the guide states that the counts and the server notes include worlds that the filter leaves out. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-cli/src/world_import.rs",74] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  | severity? should-fix 0.65 | A filter that leaves out every world is no scenario and not in Not covered; after retain the plan is empty, which would either warn that the file holds no world or reach the server with nothing to add. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: The patterns use the regex rules of the rules, with no regard to case"],"`compile_folded`, that builds the pattern with the same backtrack limit and `case_insensitive(true)`"] | fixed | 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | compile_folded repeats the whole RegexBuilder block of compile and differs by one flag. |
