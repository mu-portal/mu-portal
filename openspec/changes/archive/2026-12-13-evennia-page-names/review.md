---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-13T16:29:31+00:00
head: 8de5108c87bc9278641f6274c8b64a9a48cfdf41
round: 4
next_id: 1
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | 76711fa617288bc9dec656ea999e3b4519132beb | f86e14a39fb48b94f86538eb0dc46c91bbffd2a23053e0517dca0931320d366d | 6336caeda8bf | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 67e50b91cb171692fac1fcd7c8e90e18f3cecb59 | 863e49c96bdf7f24be2675f26df4cef2e7792dd673c9819d04575bcf25eb0904 | 6336caeda8bf | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | aeb984e16301c7023ea7d2b8c63888f134e7a578 | 5742108753776fccfa54bed64d2c24ff1791043f8e99b85b39c1cc3a048d9feb | 6660e1ae0e33 | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | 8de5108c87bc9278641f6274c8b64a9a48cfdf41 | 5742108753776fccfa54bed64d2c24ff1791043f8e99b85b39c1cc3a048d9feb | 6660e1ae0e33 | approve | 0 | 0 | 0 | 0 | the merged lower branch changed two reviewed files |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The patterns of Evennia and AresMUSH find a sender | MET | crates/mu-core/src/world/types/evennia.toml:12 — "'''^Account ([^,:="()\\[\\]“”]+?) pages: ''',"; crates/mu-core/src/world/types/evennia.toml:13 — "'''^From afar(?: \\([^)]*\\))?, ([^,:="()\\[\\]“”]+?) pages: ''',"; crates/mu-core/src/world/types/evennia.toml:14 — "'''^From afar(?: \\([^)]*\\))?, (?:to [^:]+: )?([^\\s,:="()\\[\\]“”]+?)(?:'s)?(?=[\\s,.!?;:]\|$)''',"; crates/mu-core/src/world/types/evennia.toml:15 — "'''^([^,:="()\\[\\]“”]+?) whispers: "''',"; crates/mu-core/src/world/types/aresmush.toml:12 — "'''^<PM> \\(to [^)]*\\) ([^\\s,:="()\\[\\]“”]+?)(?:'s)?(?=[\\s,.!?;:]\|$)''',"; crates/mu-core/src/player_names.rs:90 — "return PlayerName::new(captures.get(1)?.as_str());"; crates/mu-cli/tests/world_config.rs:3303 — "assert_eq!(text.lines().collect::<Vec<_>>(), expected);"; crates/mu-cli/tests/world_config.rs:3392 — "("From afar, Jo Ann pages: hi", "Jo Ann"),"; crates/mu-cli/tests/world_config.rs:3398 — "("From afar, to Aria and Carol: Bob waves", "Bob"),"; crates/mu-cli/tests/world_config.rs:3408 — "("Long distance to Bob: Aria waves", ""),"; crates/mu-cli/tests/world_config.rs:3380 — "("Account Jo Ann pages: Jo Ann waves", "Jo Ann"),"; crates/mu-cli/tests/world_config.rs:3420 — "("<PM> (to Aria<DND>, Carol<3m>) Bob waves.", "Bob")," |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Lines of Evennia | crates/mu-cli/tests/world_config.rs: names_of_evennia | covered | pass | 4 |
| Pages of Evennia in a MUSH form | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia | covered | pass | 4 |
| Sent pages of Evennia in a MUSH form | crates/mu-cli/tests/world_config.rs: sent_mush_pages_of_evennia | covered | pass | 4 |
| Lines of AresMUSH | crates/mu-cli/tests/world_config.rs: names_of_aresmush | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=sent_mush_pages_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_aresmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`

## Dropped

None.

## Lens notes

- verify: All three tasks of apply.json are done; the six verification runs, mise run check included, exited 0.
- verify: names_are runs the built binary (mu world match alpha/aria --names) against the built-in type and compares every output line with literal expected names, so the new tests fail without the two patterns of D1: line 1 of mush_pages_of_evennia gives Jo, not Jo Ann, without the first pattern, and lines 3 to 7 give no name without the second.
- verify: mu world match --names uses NameFinder of crates/mu-core/src/player_names.rs, the same first-match-decides code that the server uses (player_names.rs:62-91), so the test path is the server path.
- verify: unlisted-edge: From afar (to Aria and Carol), Jo Ann pages: hi. No scenario pins a name with a space after a receiver list. The code gives Jo Ann through evennia.toml:13, and the case shows that line 2 of mush_pages_of_evennia also passes through the pose pattern at line 14, so the parenthesis group of the pattern at line 13 has no test of its own.
- verify: Task 1.3: configuration.md at lines 367-374 lists From afar as a received page form of evennia and says nothing about a form that gives no name, so the guide needed no correction.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/world_config.rs | 6b541748fd946b2be361d67ea5e92d189500e384 |
| crates/mu-core/src/world/types/evennia.toml | cf0f4b9c1a6d0d1f134d5fbab84f86af86bd6967 |
| openspec/changes/evennia-page-names/.openspec.yaml | 0c9f834c6037b271994efba81c2187f6d6456393 |
| openspec/changes/evennia-page-names/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |
| openspec/changes/evennia-page-names/design.md | b2945acec38d3050b357e99cd515b1af284b3ba8 |
| openspec/changes/evennia-page-names/proposal.md | 98b2d0ed70f62178d012c6e93d8c74b296ad9c7b |
| openspec/changes/evennia-page-names/specs/world-config/spec.md | ed2356b247df840255e2be5d702285e215044242 |
| openspec/changes/evennia-page-names/tasks.md | sha256:d984679784c4d7fe0bb96734a30c969e926a1a1422773a476230cd7586e96efa |
| openspec/review.json | absent |

## Plan review (2026-12-13)

Verdict approve at head 76711fa617288bc9dec656ea999e3b4519132beb.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
