---
verdict: changes-requested
phase: implementation
plan: skipped
reviewed_at: 2026-12-27T17:29:27+00:00
head: 799f0f73a80c278502b26d4590255cb3746f2813
round: 2
next_id: 3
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
| R-1 | verify | blocker | in-change | The requirement gives `pages` to each line that starts with `To (<names>) you paged: `, but the rule also needs a `'` after it. `To (Ann, Bob) you paged: hello` gets only `main`, while `names.pages` finds Ann and Bob in it. | crates/mu-core/src/world/types/evennia.toml:41 — "To \\([^)]*\\)(?: you paged: '\|: )" | Make the spec sentence state what D1 and the rule do: write the form as `To (<names>) you paged: '`, with the quote mark. The code then needs no change. |  | severity? should-fix 0.63 | unmet-requirement |
| R-2 | verify | blocker | in-change | the requirement 'The type evennia takes each page in a MUSH form' is PARTIAL: All three scenarios hold and have tests. The sentence is broader than the rule: "a line that starts with `From afar`, `Long distance to <names>: `, `To (<names>): ` or `To (<names>) you paged: `". The input `To (Ann, Bob) you paged: hello` starts with the last form and gets only `main`, because the rule needs a `'` after `you paged: `. D1 states the quote mark, so the spec sentence is the likely part to correct. | review > requirement — "The type evennia takes each page in a MUSH form" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | 12d21dff4e45efe007e862617f186c01eb1a2422 | 5e23cc1e326e4c947e91e1d6a16e0028232d36f6fa0dd9f98a085cf2429fe0ae | ecc629495181 | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 799f0f73a80c278502b26d4590255cb3746f2813 | 8aa3a8ef74e4b6b079836b2957899e885fb16d7478e0f81193ae8795f9eb56ee | ecc629495181 | changes-requested | 2 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The type evennia takes each page in a MUSH form | PARTIAL | crates/mu-core/src/world/types/evennia.toml:41 — "To \\([^)]*\\)(?: you paged: '\|: )"; crates/mu-core/src/world/types/evennia.toml:25 — "^To \\(([^)]*)\\)(?: you paged)?: "; crates/mu-core/src/world/types/evennia.toml:26 — "^Long distance to \\(?([^):]+?)\\)?: "; crates/mu-cli/tests/world_config.rs:3379 — "("To (Ann, Bob): Carl waves.", "pages,main"),"; crates/mu-cli/tests/world_config.rs:4161 — "["Ann+Bob", "Ann+Bob", "Ann", "Ann+Bob", "Ann"]"; crates/mu-cli/tests/world_config.rs:4173 — "pages_of("evennia", &received)," | All three scenarios hold and have tests. The sentence is broader than the rule: "a line that starts with `From afar`, `Long distance to <names>: `, `To (<names>): ` or `To (<names>) you paged: `". The input `To (Ann, Bob) you paged: hello` starts with the last form and gets only `main`, because the rule needs a `'` after `you paged: `. D1 states the quote mark, so the spec sentence is the likely part to correct. | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Streams of the MUSH forms | crates/mu-cli/tests/world_config.rs: mush_forms_of_evennia_are_pages | covered | pass | 2 |
| Persons of the sent MUSH forms | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia_name_their_persons | covered | pass | 2 |
| Persons of the received MUSH forms | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia_name_their_persons | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_forms_of_evennia_are_pages)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia_name_their_persons)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_that_are_not_pages_on_evennia)'` (round 2)
- exit 0: `mise run lint:changes` (round 2)
- exit 0: `mise run check` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_forms_of_evennia_are_pages)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia_name_their_persons)'` (round 2)

## Dropped

None.

## Lens notes

- verify: The sentence of the requirement also says `From afar` with no comma, while the rule needs `From afar, ` or `From afar (…), `. A line such as `From afar you hear thunder.` stays in `main`, which is right for a line that is no page. Name the two real forms in the sentence in the same edit as ver-1.
- verify: unlisted-edge: `From afar, to Ann: Jo Bob pages: hi` gives the sender `Jo`, because the pattern of a sender before ` pages: ` takes no list of the form `to …: `. No scenario, issue line or known game form holds this mix.
- verify: unlisted-edge: `From afar, (To Ann and Bob), Jo Bob pages: hi` with `--pages` has no test. The pattern at evennia.toml:27 gives the whole name. The tested line with the sender Cara also passes through the pose pattern at line 28.
- verify: The read check of task 1.3 holds: configuration.md:395 lists `To (Bob, Carol): …` for evennia in the column of the pages that you send.
- verify: D1, D2 and I1 hold at head. The line `To (Bob) you bow.` in lines_that_are_not_pages_on_evennia is the test of I1.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 2 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/world/types/evennia.toml",41] | fixed | 16ee141cb920a4213619b92c915b5ff14aaf3dba | 2 |  | severity? should-fix 0.63 | The requirement gives `pages` to each line that starts with `To (<names>) you paged: `, but the rule also needs a `'` after it. `To (Ann, Bob) you paged: hello` gets only `main`, while `names.pages` finds Ann and Bob in it. |
| R-2 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The type evennia takes each page in a MUSH form"] | fixed | 16ee141cb920a4213619b92c915b5ff14aaf3dba | 2 |  |  | the requirement 'The type evennia takes each page in a MUSH form' is PARTIAL: All three scenarios hold and have tests. The sentence is broader than the rule: "a line that starts with `From afar`, `Long distance to <names>: `, `To (<names>): ` or `To (<names>) you paged: `". The input `To (Ann, Bob) you paged: hello` starts with the last form and gets only `main`, because the rule needs a `'` after `you paged: `. D1 states the quote mark, so the spec sentence is the likely part to correct. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Fixed-20261227-122246.023.yaml | a9fba45a25202f63bbd01da5a89b169a3476eeda | sha256:77e1e86f041f4661a993d59334bcf62f1ac8e0e12d441311574dba8a23ad81d3 |
| crates/mu-cli/tests/world_config.rs | 1d0089ee166166bfbb693ddc6757fcacd16b23e8 | sha256:b6f8dda2dec5946d91d55c55c92d88b86acaa01fa15a38a7b530c0e99dc8a81b |
| crates/mu-core/src/world/types/evennia.toml | 15932a335e5ba4479f1d054bbff6580d4d1b1377 | sha256:b3748ad6ddfa70f67b2f47932b972bed2f2077a60f1785f6124fcdabaf36b051 |
| docs/src/content/docs/guides/configuration.md | bc0446d0a71b7cf2f0c45999309bddb150fe559f | sha256:49b89d3fca65d36b8721fb93aac1697b7f52da4df7e3f1a21da7bc5ab7af6647 |
| openspec/changes/evennia-mush-pages/.openspec.yaml | 76b6fcf022ce3cdd171d109f32f8bd41be290258 |  |
| openspec/changes/evennia-mush-pages/clarify.md | 8dfdff65d0e010b2a69c2a96ed63563608831f82 |  |
| openspec/changes/evennia-mush-pages/design.md | 7659c59c994175ef080832615bbff6462044e3f7 |  |
| openspec/changes/evennia-mush-pages/explore.md | 0f900a7079fbeb06b35efa850597e7d8c20261f0 |  |
| openspec/changes/evennia-mush-pages/proposal.md | d87d79735f4bc53945156def6b3907ceddf7e3e6 |  |
| openspec/changes/evennia-mush-pages/specs/world-config/spec.md | 3c7194b84601381ac056a378418f9fd2b63e0e21 |  |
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
