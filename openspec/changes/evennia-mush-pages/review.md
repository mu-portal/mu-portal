---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-27T17:45:09+00:00
head: 0d733489ecbd0159a4cf74aa00b1d0a7188cdcd8
round: 4
next_id: 6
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
| R-2 | verify | blocker | in-change | the requirement 'The type evennia takes each page in a MUSH form' is PARTIAL: All three scenarios hold and have tests that fail without the behavior. The sentence is broader: "SHALL find in each of these forms the listed persons, and the sender of a received one." The input `From afar, to Ann and Bob: Jo Ann pages: hi` starts with `From afar, ` and gives `Ann+Bob+Jo`, not `Ann+Bob+Jo Ann`. It is no pose, so neither the non-goal nor `## Not covered` lists it. Either the pattern on line 27 takes this list, or the design lists the input. | review > requirement — "The type evennia takes each page in a MUSH form" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-5 | verify | blocker | in-change | A received page with text whose list stands as `to <names>: ` cuts a sender of two words. `From afar, to Ann and Bob: Jo Ann pages: hi` gives `Ann+Bob+Jo`, not `Ann+Bob+Jo Ann`, so the page gets a tab for `Jo`. The pattern for ` pages: ` reads a list only in parentheses, so the pose pattern takes the line and one word. `## Not covered` lists a two-word sender only for a pose. | crates/mu-core/src/world/types/evennia.toml:27 — "(?: ?\\([^()]*\\))? pages: " | Put the optional group `(?:[Tt]o (?:\\(([^:]+?)\\)\|([^:]+?)): )?` of line 28 before the sender in the pattern of line 27, and add the line to the scenario and its test. If no game prints this form, list it in `## Not covered` of design.md instead. |  | severity? should-fix 0.80 | wrong-behaviour |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-2 | blocker | deferred | No known Evennia game prints a to-list before a page with text. The operator chose to log new findings of the last pass and not to fix them. | https://github.com/mu-portal/mu-portal/issues/940 |
| R-5 | blocker | deferred | No known Evennia game prints a to-list before a page with text. The operator chose to log new findings of the last pass and not to fix them. | https://github.com/mu-portal/mu-portal/issues/940 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | 12d21dff4e45efe007e862617f186c01eb1a2422 | 5e23cc1e326e4c947e91e1d6a16e0028232d36f6fa0dd9f98a085cf2429fe0ae | ecc629495181 | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 799f0f73a80c278502b26d4590255cb3746f2813 | 8aa3a8ef74e4b6b079836b2957899e885fb16d7478e0f81193ae8795f9eb56ee | ecc629495181 | changes-requested | 2 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 3361da58a951d039e5865896ccdc11cfd58a8ae5 | c94b0d0fe7a82eddde22733aaacbf160a44bfd4d33721ff8068f73eed76d7625 | 09709a2cf453 | changes-requested | 2 | 0 | 1 | 1 |  |
| 4 | implementation | pass | 0d733489ecbd0159a4cf74aa00b1d0a7188cdcd8 | 0c3b6c34d65facc2234f54b9c8847103a2e65ae983559fb6f8a75188857528bb | 079b0d698f53 | changes-requested | 1 | 0 | 1 | 2 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The type evennia takes each page in a MUSH form | PARTIAL | crates/mu-core/src/world/types/evennia.toml:41 — "To \\((?:[^()]\|\\([^()]*\\))*\\)(?: you paged: '\|: )"; crates/mu-core/src/world/types/evennia.toml:25 — "^To \\(((?:[^()]\|\\([^()]*\\))*)\\)(?: you paged: '\|: )"; crates/mu-core/src/world/types/evennia.toml:27 — "(?: ?\\([^()]*\\))? pages: "; crates/mu-cli/tests/world_config.rs:3379 — "("To (Ann, Bob): Carl waves.", "pages,main"),"; crates/mu-cli/tests/world_config.rs:4164 — "pages_of("evennia", &sent),"; crates/mu-cli/tests/world_config.rs:4185 — "pages_of("evennia", &received)," | All three scenarios hold and have tests that fail without the behavior. The sentence is broader: "SHALL find in each of these forms the listed persons, and the sender of a received one." The input `From afar, to Ann and Bob: Jo Ann pages: hi` starts with `From afar, ` and gives `Ann+Bob+Jo`, not `Ann+Bob+Jo Ann`. It is no pose, so neither the non-goal nor `## Not covered` lists it. Either the pattern on line 27 takes this list, or the design lists the input. | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Streams of the MUSH forms | crates/mu-cli/tests/world_config.rs: mush_forms_of_evennia_are_pages | covered | pass | 4 |
| Persons of the sent MUSH forms | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia_name_their_persons | covered | pass | 4 |
| Persons of the received MUSH forms | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia_name_their_persons | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_forms_of_evennia_are_pages)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia_name_their_persons)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_that_are_not_pages_on_evennia)'` (round 4)
- exit 0: `mise run lint:changes` (round 4)
- exit 0: `mise run check` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_forms_of_evennia_are_pages)'` (round 4)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia_name_their_persons)'` (round 4)

## Dropped

None.

## Lens notes

- verify: The input of ver-1 comes from a trace of the patterns, not from a run. No artifact shows a game that prints this combination; the scenarios hold its two parts apart.
- verify: unlisted-edge: `From afar, Jo Ann pages you.`, a page with no text, gives `Jo`. The words can also be a pose, so no mark ends the name, but `## Not covered` lists the two-word sender only for a pose.
- verify: `names.patterns` of evennia, which this change does not touch, still reads no alias: `From afar, Jo Ann (J) pages: hi` gives the sender name `Jo` there. The tabs use `names.pages`, so they are right.
- verify: The defects of R-1 to R-4 are gone at head: the requirement now states the quote mark, and the rule and `names.pages` read an alias in the list and after the sender.
- verify: The read check of task 1.3 holds: the row of `evennia` lists `To (Bob, Carol): …` under the pages that the player sends.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/world/types/evennia.toml",41] | resolved | resolved in round 3 from fixed 16ee141cb920a4213619b92c915b5ff14aaf3dba | 2 |  | severity? should-fix 0.63 | The requirement gives `pages` to each line that starts with `To (<names>) you paged: `, but the rule also needs a `'` after it. `To (Ann, Bob) you paged: hello` gets only `main`, while `names.pages` finds Ann and Bob in it. |
| R-2 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The type evennia takes each page in a MUSH form"] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/940; reason: No known Evennia game prints a to-list before a page with text. The operator chose to log new findings of the last pass and not to fix them. | 3 | operator override |  | the requirement 'The type evennia takes each page in a MUSH form' is PARTIAL: All three scenarios hold and have tests. The sentence is broader than the rule: "a line that starts with `From afar`, `Long distance to <names>: `, `To (<names>): ` or `To (<names>) you paged: `". The input `To (Ann, Bob) you paged: hello` starts with the last form and gets only `main`, because the rule needs a `'` after `you paged: `. D1 states the quote mark, so the spec sentence is the likely part to correct. |
| R-3 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/world/types/evennia.toml",41] | resolved | resolved in round 4 from fixed 0a3e6dfd24478ff3ca83c7cf59d0d12971ff3f62 | 3 |  | severity? should-fix 0.88 | A `To (…)` page whose list holds an alias is no page. `To (Ann (A), Bob): Carl waves.` gets only `main` and names nobody, because `[^)]*` ends the list at the `)` of the alias. The same holds for `To (Ann (A), Bob) you paged: 'hello'`. `## Not covered` lists this alias only for `Long distance to ` and `From afar (…), `. |
| R-4 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/world/types/evennia.toml",27] | resolved | resolved in round 4 from fixed 0a3e6dfd24478ff3ca83c7cf59d0d12971ff3f62 | 3 |  | severity? should-fix 0.82 | A received page whose sender has an alias gives a wrong person or none. `From afar, Jo Ann (J) pages: hi` gives `Jo`: the text pattern refuses the parentheses, and the pose pattern then takes one word. `From afar, Cara(C) waves.` names nobody. `## Not covered` lists an alias in the list of receivers, not one after the sender. |
| R-5 | 4 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-core/src/world/types/evennia.toml",27] | deferred | ticket: https://github.com/mu-portal/mu-portal/issues/940; reason: No known Evennia game prints a to-list before a page with text. The operator chose to log new findings of the last pass and not to fix them. |  | operator override | severity? should-fix 0.80 | A received page with text whose list stands as `to <names>: ` cuts a sender of two words. `From afar, to Ann and Bob: Jo Ann pages: hi` gives `Ann+Bob+Jo`, not `Ann+Bob+Jo Ann`, so the page gets a tab for `Jo`. The pattern for ` pages: ` reads a list only in parentheses, so the pose pattern takes the line and one word. `## Not covered` lists a two-word sender only for a pose. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Fixed-20261227-122246.023.yaml | a9fba45a25202f63bbd01da5a89b169a3476eeda | sha256:77e1e86f041f4661a993d59334bcf62f1ac8e0e12d441311574dba8a23ad81d3 |
| crates/mu-cli/tests/world_config.rs | 0aa1a3bc90c37632a80dcc6aeab0a84da5b9be0b | sha256:c8785037df7c6dd693d657d51407fb565892a06f9046c3251f526794e2703710 |
| crates/mu-core/src/world/types/evennia.toml | b713e70f98bb9f34458546cb08489b626a27bdee | sha256:dd95b54d05b63dd21a8607400fd231c881b7ffdc5295b6b0640245a30fd0cb7b |
| docs/src/content/docs/guides/configuration.md | f302d189863e8b2efb841887e3482a8614e69970 | sha256:1426000b4f1ee33ec60fd736f663415484d11eb2499c717d091d2f5a01a1d417 |
| openspec/changes/evennia-mush-pages/.openspec.yaml | 76b6fcf022ce3cdd171d109f32f8bd41be290258 |  |
| openspec/changes/evennia-mush-pages/clarify.md | 8dfdff65d0e010b2a69c2a96ed63563608831f82 |  |
| openspec/changes/evennia-mush-pages/design.md | 5a3cf8997ce90be9e38563c534bdecc5fb4391c4 |  |
| openspec/changes/evennia-mush-pages/explore.md | 0f900a7079fbeb06b35efa850597e7d8c20261f0 |  |
| openspec/changes/evennia-mush-pages/proposal.md | d87d79735f4bc53945156def6b3907ceddf7e3e6 |  |
| openspec/changes/evennia-mush-pages/specs/world-config/spec.md | ad30c34ac5167e1781f476aa52c178bb0c11fa7c |  |
| openspec/changes/evennia-mush-pages/tasks.md | sha256:60b26bea0fe1be29f14e020d2b9abd9142b1c9faf783febddd1938727546ad3d |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-27)

Verdict approve at head 12d21dff4e45efe007e862617f186c01eb1a2422.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
