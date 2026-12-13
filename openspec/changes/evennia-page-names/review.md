---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-13T15:58:50+00:00
head: aeb984e16301c7023ea7d2b8c63888f134e7a578
round: 3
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

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The patterns of Evennia and AresMUSH find a sender | MET | crates/mu-core/src/world/types/evennia.toml:13 — "'''^From afar(?: \\([^)]*\\))?, ([^,:="()\\[\\]“”]+?) pages: ''',"; crates/mu-core/src/world/types/evennia.toml:14 — "'''^From afar(?: \\([^)]*\\))?, (?:to [^:]+: )?([^\\s,:="()\\[\\]“”]+?)(?:'s)?(?=[\\s,.!?;:]\|$)''',"; crates/mu-core/src/world/types/evennia.toml:12 — "'''^Account ([^,:="()\\[\\]“”]+?) pages: ''',"; crates/mu-core/src/world/types/aresmush.toml:12 — "'''^<PM> \\(to [^)]*\\) ([^\\s,:="()\\[\\]“”]+?)(?:'s)?(?=[\\s,.!?;:]\|$)''',"; crates/mu-core/src/player_names.rs:90 — "return PlayerName::new(captures.get(1)?.as_str());"; crates/mu-cli/tests/world_config.rs:3389 — "("From afar, Jo Ann pages: hi", "Jo Ann"),"; crates/mu-cli/tests/world_config.rs:3395 — "("From afar, to Aria and Carol: Bob waves", "Bob"),"; crates/mu-cli/tests/world_config.rs:3405 — "("Long distance to Bob: Aria waves", ""),"; crates/mu-cli/tests/world_config.rs:3300 — "assert_eq!(text.lines().collect::<Vec<_>>(), expected);" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Lines of Evennia | crates/mu-cli/tests/world_config.rs: names_of_evennia | covered | pass | 3 |
| Pages of Evennia in a MUSH form | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia | covered | pass | 3 |
| Sent pages of Evennia in a MUSH form | crates/mu-cli/tests/world_config.rs: sent_mush_pages_of_evennia | covered | pass | 3 |
| Lines of AresMUSH | crates/mu-cli/tests/world_config.rs: names_of_aresmush | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `mise run check`
- exit 0: `gh stack view --json`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=sent_mush_pages_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_aresmush)'`

## Dropped

None.

## Lens notes

- verify: All three tasks of apply.json are done, and every verification run passed (0 failed), including mise run check and gh stack view --json.
- verify: Each line of mush_pages_of_evennia pins one part of the patterns: line 1 fails if the pose pattern comes first (it gives Jo), line 4 fails without (?:'s)?, line 6 fails without the parenthesis group, and line 7 fails without (?:to [^:]+: )? (it gives to).
- verify: The two new patterns follow D1: the pose pattern of pennmush.toml with the parenthesis group of the evennia page rule, plus the to …: skip of tinymux.toml. The page rule mux-page of evennia.toml takes the same From afar forms.
- verify: Task 1.3: configuration.md at head states no form of the evennia page rule that gives no name, so no correction was needed.
- verify: player_names.rs sender() returns the group 1 of the first pattern that matches, so the order of names.patterns in evennia.toml decides as design.md Context states.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/world_config.rs | b5ac6725d46039609ec87d41bb2fcf5a12a08cc6 |
| crates/mu-core/src/world/types/evennia.toml | bfa467a3cf1a2d2aca31d1da5ebf8094e99399b6 |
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
