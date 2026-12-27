---
verdict: changes-requested
phase: implementation
plan: skipped
reviewed_at: 2026-12-27T17:35:00+00:00
head: 3361da58a951d039e5865896ccdc11cfd58a8ae5
round: 3
next_id: 5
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
| R-2 | verify | blocker | in-change | the requirement 'The type evennia takes each page in a MUSH form' is PARTIAL: All three scenarios hold and have tests that fail without the patterns. The sentence is broader: "a line that starts with ... `To (<names>): ` or `To (<names>) you paged: '`". The input `To (Ann (A), Bob): Carl waves.` gets only `main` and no person (ver-1). For "the sender of a received one", `From afar, Jo Ann (J) pages: hi` gives `Jo` (ver-2). `## Not covered` lists neither input. Either extend the patterns or list the inputs there. | review > requirement — "The type evennia takes each page in a MUSH form" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-3 | verify | blocker | in-change | A `To (…)` page whose list holds an alias is no page. `To (Ann (A), Bob): Carl waves.` gets only `main` and names nobody, because `[^)]*` ends the list at the `)` of the alias. The same holds for `To (Ann (A), Bob) you paged: 'hello'`. `## Not covered` lists this alias only for `Long distance to ` and `From afar (…), `. | crates/mu-core/src/world/types/evennia.toml:41 — "To \\([^)]*\\)(?: you paged: '\|: )" | In both patterns, let the list hold a pair of parentheses, such as `\\(((?:[^()]\|\\([^()]*\\))*)\\)`, correct the pattern that D1 quotes, and add the line to the streams scenario, the sent-persons scenario and their tests. If the alias is not wanted here, add the `To (…)` forms to that line of `## Not covered`. |  | severity? should-fix 0.88 | unmet-requirement |
| R-4 | verify | blocker | in-change | A received page whose sender has an alias gives a wrong person or none. `From afar, Jo Ann (J) pages: hi` gives `Jo`: the text pattern refuses the parentheses, and the pose pattern then takes one word. `From afar, Cara(C) waves.` names nobody. `## Not covered` lists an alias in the list of receivers, not one after the sender. | crates/mu-core/src/world/types/evennia.toml:27 — "([^,:="()\\[\\]“”]+?) pages: " | Allow an optional alias, such as `(?: ?\\([^)]*\\))?`, after the sender in both patterns, and add the two lines to the received-persons scenario and its test. If the alias is not wanted here, add an alias after the sender to `## Not covered`. |  | severity? should-fix 0.82 | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | 12d21dff4e45efe007e862617f186c01eb1a2422 | 5e23cc1e326e4c947e91e1d6a16e0028232d36f6fa0dd9f98a085cf2429fe0ae | ecc629495181 | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 799f0f73a80c278502b26d4590255cb3746f2813 | 8aa3a8ef74e4b6b079836b2957899e885fb16d7478e0f81193ae8795f9eb56ee | ecc629495181 | changes-requested | 2 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 3361da58a951d039e5865896ccdc11cfd58a8ae5 | c94b0d0fe7a82eddde22733aaacbf160a44bfd4d33721ff8068f73eed76d7625 | 09709a2cf453 | changes-requested | 2 | 0 | 1 | 1 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The type evennia takes each page in a MUSH form | PARTIAL | crates/mu-core/src/world/types/evennia.toml:41 — "To \\([^)]*\\)(?: you paged: '\|: )"; crates/mu-core/src/world/types/evennia.toml:25 — "^To \\(([^)]*)\\)(?: you paged: '\|: )"; crates/mu-cli/tests/world_config.rs:3379 — "("To (Ann, Bob): Carl waves.", "pages,main"),"; crates/mu-cli/tests/world_config.rs:4161 — "["Ann+Bob", "Ann+Bob", "Ann", "Ann+Bob", "Ann"]"; crates/mu-cli/tests/world_config.rs:4176 — "pages_of("evennia", &received)," | All three scenarios hold and have tests that fail without the patterns. The sentence is broader: "a line that starts with ... `To (<names>): ` or `To (<names>) you paged: '`". The input `To (Ann (A), Bob): Carl waves.` gets only `main` and no person (ver-1). For "the sender of a received one", `From afar, Jo Ann (J) pages: hi` gives `Jo` (ver-2). `## Not covered` lists neither input. Either extend the patterns or list the inputs there. | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Streams of the MUSH forms | crates/mu-cli/tests/world_config.rs: mush_forms_of_evennia_are_pages | covered | pass | 3 |
| Persons of the sent MUSH forms | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia_name_their_persons | covered | pass | 3 |
| Persons of the received MUSH forms | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia_name_their_persons | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_forms_of_evennia_are_pages)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia_name_their_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_that_are_not_pages_on_evennia)'` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_forms_of_evennia_are_pages)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia_name_their_persons)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The defect of R-1 and R-2 is gone: the requirement now names the form with its quote mark, `To (<names>) you paged: '`, as the rule does.
- verify: The findings come from a read of the patterns. No test or run at head has a line with these aliases.
- verify: unlisted-edge: `From afar, to Ann and Bob: Jo Ann pages: hi`, a list that ends in a colon before a page with text, gives the sender `Jo`. No artifact shows a game that sends this mix.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/world/types/evennia.toml",41] | resolved | resolved in round 3 from fixed 16ee141cb920a4213619b92c915b5ff14aaf3dba | 2 |  | severity? should-fix 0.63 | The requirement gives `pages` to each line that starts with `To (<names>) you paged: `, but the rule also needs a `'` after it. `To (Ann, Bob) you paged: hello` gets only `main`, while `names.pages` finds Ann and Bob in it. |
| R-2 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The type evennia takes each page in a MUSH form"] | fixed | 0a3e6dfd24478ff3ca83c7cf59d0d12971ff3f62 | 3 |  |  | the requirement 'The type evennia takes each page in a MUSH form' is PARTIAL: All three scenarios hold and have tests. The sentence is broader than the rule: "a line that starts with `From afar`, `Long distance to <names>: `, `To (<names>): ` or `To (<names>) you paged: `". The input `To (Ann, Bob) you paged: hello` starts with the last form and gets only `main`, because the rule needs a `'` after `you paged: `. D1 states the quote mark, so the spec sentence is the likely part to correct. |
| R-3 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/world/types/evennia.toml",41] | fixed | 0a3e6dfd24478ff3ca83c7cf59d0d12971ff3f62 | 3 |  | severity? should-fix 0.88 | A `To (…)` page whose list holds an alias is no page. `To (Ann (A), Bob): Carl waves.` gets only `main` and names nobody, because `[^)]*` ends the list at the `)` of the alias. The same holds for `To (Ann (A), Bob) you paged: 'hello'`. `## Not covered` lists this alias only for `Long distance to ` and `From afar (…), `. |
| R-4 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/world/types/evennia.toml",27] | fixed | 0a3e6dfd24478ff3ca83c7cf59d0d12971ff3f62 | 3 |  | severity? should-fix 0.82 | A received page whose sender has an alias gives a wrong person or none. `From afar, Jo Ann (J) pages: hi` gives `Jo`: the text pattern refuses the parentheses, and the pose pattern then takes one word. `From afar, Cara(C) waves.` names nobody. `## Not covered` lists an alias in the list of receivers, not one after the sender. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Fixed-20261227-122246.023.yaml | a9fba45a25202f63bbd01da5a89b169a3476eeda | sha256:77e1e86f041f4661a993d59334bcf62f1ac8e0e12d441311574dba8a23ad81d3 |
| crates/mu-cli/tests/world_config.rs | ac3347d600af74e010063d1a555d33813db45c90 | sha256:64f447596e0d8580eed0870a9f0adc1f37b63850a1725b2f522bbdddeaca079c |
| crates/mu-core/src/world/types/evennia.toml | fafc5dca1c2c7906ec2aa3115b3d7fd73b036f65 | sha256:de1ff1023e8f7a8ea9bc59a1a99a0859855388ec3970e4323e7134943137b31e |
| docs/src/content/docs/guides/configuration.md | f302d189863e8b2efb841887e3482a8614e69970 | sha256:1426000b4f1ee33ec60fd736f663415484d11eb2499c717d091d2f5a01a1d417 |
| openspec/changes/evennia-mush-pages/.openspec.yaml | 76b6fcf022ce3cdd171d109f32f8bd41be290258 |  |
| openspec/changes/evennia-mush-pages/clarify.md | 8dfdff65d0e010b2a69c2a96ed63563608831f82 |  |
| openspec/changes/evennia-mush-pages/design.md | ab4de802fdadbd3b2ef156e976ae3a17b0564784 |  |
| openspec/changes/evennia-mush-pages/explore.md | 0f900a7079fbeb06b35efa850597e7d8c20261f0 |  |
| openspec/changes/evennia-mush-pages/proposal.md | d87d79735f4bc53945156def6b3907ceddf7e3e6 |  |
| openspec/changes/evennia-mush-pages/specs/world-config/spec.md | ea59a3e6473c12023d98e9c58baa5094b5b9cbe6 |  |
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
