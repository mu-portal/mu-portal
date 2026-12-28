# Design

## Context

`page_list` in `crates/mu-core/src/player_names.rs` splits the text that a page pattern captures, and `without_mark` drops a last part in `(...)` or `<...>`. A `[` is no character of a player name, so a part with `[Web]` gives no name.

## Goals / Non-Goals

**Goals:** a person with the web mark gets a page name.

**Non-Goals:** to change a pattern of a world type.

## Decisions

### D1: `without_mark` also takes `]`

A third arm of the same match opens at `[`. It serves each game type, because the list is one for all types and the change can only turn no name into a name.

A page pattern of `aresmush` that skips the mark is the other way. The pattern captures the whole list as one group, so it cannot drop a mark of one name.

## Risks / Trade-offs

- [A game words its mark with a comma] → the list splits there and the person gets no name, as today.

## Requirement map

| Requirement | Decision |
|---|---|
| The names of a page come from each group of the match | D1 |

## Reuse

- The two arms of `without_mark` in `crates/mu-core/src/player_names.rs`.
- The test helpers `pages_of` and `names_are` in `crates/mu-cli/tests/world_config.rs`.

## Invariants

I1: A part of a page list that gave a name before gives the same name. Enforced: `crates/mu-core/src/player_names.rs`, where the new arm runs only for a part that ends in `]`, and no name holds `]`. Test: `aliases_and_marks`.

## Not covered

- A name with two last parts, such as `Ann(A)[Web]`: only the last one goes, as with the two other forms, and AresMUSH writes one.
- A mark that a game words with a comma: the list splits at each comma first.
