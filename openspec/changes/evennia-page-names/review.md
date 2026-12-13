---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-13T15:52:44+00:00
head: 67e50b91cb171692fac1fcd7c8e90e18f3cecb59
round: 2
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

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The patterns of Evennia and AresMUSH find a sender | MET | crates/mu-core/src/world/types/evennia.toml:13 — "'''^From afar(?: \\([^)]*\\))?, ([^,:="()\\[\\]“”]+?) pages: ''',"; crates/mu-core/src/world/types/evennia.toml:14 — "'''^From afar(?: \\([^)]*\\))?, ([^\\s,:="()\\[\\]“”]+?)(?:'s)?(?=[\\s,.!?;:]\|$)''',"; crates/mu-core/src/world/types/evennia.toml:12 — "'''^Account ([^,:="()\\[\\]“”]+?) pages: ''',"; crates/mu-cli/tests/world_config.rs:3389 — "("From afar, Jo Ann pages: hi", "Jo Ann"),"; crates/mu-cli/tests/world_config.rs:3403 — "("Long distance to Bob: Aria waves", ""),"; crates/mu-cli/tests/world_config.rs:3377 — "("Account Jo Ann pages: Jo Ann waves", "Jo Ann"),"; crates/mu-cli/tests/world_config.rs:3414 — "("<PM> (to Aria) Bob says, \\"hi\\"", "Bob"),"; crates/mu-cli/tests/world_config.rs:3300 — "assert_eq!(text.lines().collect::<Vec<_>>(), expected);" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Lines of Evennia | crates/mu-cli/tests/world_config.rs: names_of_evennia | covered | pass | 2 |
| Pages of Evennia in a MUSH form | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia | covered | pass | 2 |
| Sent pages of Evennia in a MUSH form | crates/mu-cli/tests/world_config.rs: sent_mush_pages_of_evennia | covered | pass | 2 |
| Lines of AresMUSH | crates/mu-cli/tests/world_config.rs: names_of_aresmush | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `gh stack view --json`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=sent_mush_pages_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_aresmush)'`

## Dropped

None.

## Lens notes

- verify: D1 calls the second pattern 'the pose pattern of crates/mu-core/src/world/types/pennmush.toml'. The evennia copy at evennia.toml:14 uses the prefix From afar(?: \\([^)]*\\))? where pennmush.toml:6 has From afar(?: \\(to [^)]*\\))?. The evennia form agrees with the evennia page rule at evennia.toml:20 and with the Context of design.md, which task 1.1 asks for, so no decision-drift finding is raised. The author may wish to name the difference in D1.
- verify: mush_pages_of_evennia fails without either new pattern: without the pattern at evennia.toml:13 the first line gives Jo, not Jo Ann; without the one at evennia.toml:14 the pose lines and 'pages you.' give no name.
- verify: sent_mush_pages_of_evennia is a negative test: no pattern of evennia.toml:12-15 matches 'Long distance to' or 'You paged', so it would fail only if a pattern started to match them, which is what D2 and the scenario forbid.
- verify: names_are (world_config.rs:3292) runs the built binary with 'world match alpha/aria --names' on a game that extends the built-in type, loaded by include_str at crates/mu-core/src/world/builtin.rs:30, and compares each output line exactly, so each name in the THEN is asserted.
- verify: Task 1.3: the guide configuration.md lines 362-372 list the From afar form for evennia and say nothing that a form gives no name, so no correction was needed.
- verify: All three verification runs passed (exit 0).

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/world_config.rs | c6ee16327233e0076e2c7bf930e6da696ed7343d |
| crates/mu-core/src/world/types/evennia.toml | 1c7d25a22b8e66faa676e456dbb859261a76c270 |
| openspec/changes/evennia-page-names/.openspec.yaml | 0c9f834c6037b271994efba81c2187f6d6456393 |
| openspec/changes/evennia-page-names/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |
| openspec/changes/evennia-page-names/design.md | 20f3e956020d474f90b6bc997c50bb88b3024a94 |
| openspec/changes/evennia-page-names/proposal.md | 98b2d0ed70f62178d012c6e93d8c74b296ad9c7b |
| openspec/changes/evennia-page-names/specs/world-config/spec.md | de912278b317460adeaa66fc05f6868a8c209445 |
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
