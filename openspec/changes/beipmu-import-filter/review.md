---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-14T16:03:31+00:00
head: 1ef1ed694f5bc9a3ac21631d026710a6b842c8d5
round: 2
next_id: 15
lenses:
  spec-lint: blocked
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
| R-14 | spec-lint | blocker | in-change | spec_check.py: unmapped design.md "The import makes one world for each character" the requirement has no line in ## Requirement map | review > spec-check — "unmapped design.md "The import makes one world for each character" the requirement has no line in ## Requirement map" | fix the artifact so that the rule unmapped passes |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 378bf9ceddf21e9b2dcddd7283e455d2992a722e | 694b0c48a7cdd28931bed7c4359f91251b064926522b4f018f2b4f6c0efe46ca | 8ac7ede9f16f | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 1ef1ed694f5bc9a3ac21631d026710a6b842c8d5 | ebb85999424a34cf97b035b25dade5fb0995184fb25f34db94ebe48d8ae29015 | 4e4d6e4069d1 | changes-requested | 1 | 0 | 0 | 0 |  |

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
| R-14 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"unmapped design.md \\"The import makes one world for each character\\" the requirement has no line in ## Requirement map"] | fixed | 74ed03e74801010281e3ad079688a22b5357ad05 | 2 |  |  | spec_check.py: unmapped design.md "The import makes one world for each character" the requirement has no line in ## Requirement map |
