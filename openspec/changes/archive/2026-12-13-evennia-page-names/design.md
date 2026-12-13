# Design

## Context

See proposal.md. `names.patterns` is a list, and the first pattern that matches decides. Its group 1 is the name. The change `builtin-line-rules` gives the page rule of `evennia` the forms `Account NAME pages: ` and `From afar(?: \([^)]*\))?, `.

## Goals / Non-Goals

**Goals:**

- The fix is data in the TOML file of the type.

**Non-Goals:**

- A name with a space in a pose.

## Decisions

### D1: Two patterns for the `From afar` form

After the pattern of `Account NAME pages: `, the list gets two patterns. The first is `^From afar(?: \([^)]*\))?, ([^,:="()\[\]“”]+?) pages: `, which keeps a name with a space. Evennia permits such a name. The second is the pose pattern of `crates/mu-core/src/world/types/pennmush.toml`, which takes the first word. It takes any text in the parentheses, as the page rule of `evennia` does, and it also skips `to …: `, as `crates/mu-core/src/world/types/tinymux.toml` does. Without that part, the name of `From afar, to Aria: Bob waves` is `to`.

Alternative: the pose pattern alone, as the other types have. Rejected: it gives `Jo` for `From afar, Jo Ann pages: hi`, and then `page ` completes a name that does not exist.

### D2: No pattern for a page that you send

`Long distance to …` and `You paged … with: …` name the receivers, not a sender. The typed line already gives the receivers.

## Risks / Trade-offs

- [A pose holds `pages: `] → The name is wrong. The user sees it in the completion menu only, and the line does not change.
- [The game changes its format again] → No name, as today. The user sets `names.patterns`.

## Requirement map

| Requirement | Decision |
|---|---|
| The patterns of Evennia and AresMUSH find a sender | D1, D2 |

## Reuse

- The pose pattern: `crates/mu-core/src/world/types/pennmush.toml`.
- The list of the type: `crates/mu-core/src/world/types/evennia.toml`.
- The test helper `names_are`: `crates/mu-cli/tests/world_config.rs`.

## Invariants

None.

## Not covered

- A name with a space in a pose or in `From afar, … pages you.`: no mark ends the name.
- A pose whose text holds `pages: ` before any `,`, `:`, `=`, quote or bracket: it gives a wrong name.
- A MUSH form of a whisper: nobody showed one from an Evennia game.
- A typographic apostrophe, as in `Bob’s`: it stays in the name, as on the other types.
- A live test of these forms: the Evennia of the test writes its default form only.
