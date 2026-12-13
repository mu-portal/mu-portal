# Design

## Context

See proposal.md. `mux.page` returns `nil` for a line with no `=`, and the requirement "The module mux reads a page" states that. `CmdPage` of the pinned Evennia, `evennia/commands/default/comms.py`, sends an argument with no `=` whose first word is no account to the last accounts paged, and reads a `:` at its start as a pose. It writes a page that you receive as `Account NAME pages: ` and one that you send as `You paged NAME with: `. So the `From afar`, `Long distance to` and `To (…) you paged` forms come from the code of a game, not from Evennia.

## Goals / Non-Goals

**Goals:**

- The change stays in the files of the type `evennia`.

**Non-Goals:**

- A change of the module `@mu/mux`, or of the other types.

## Decisions

### D1: The script reads the form itself

For a line that `mux.page` does not read, `mux-page.lua` puts a placeholder name and `=` after the command word, and reads the result with `mux.page`. If the mark is `;`, the result is `page :` and the text. So the test of the command word stays in `@mu/mux`.

Alternative: a pattern of the command word in the script. Rejected: it is a second copy of the split of `mux.page`. Alternative: let `mux.page` read a page with no name. Rejected: it changes the module for each type and each user script, and only Evennia needs it.

The issue asks whether `p ;text` can be a page to a name that starts with `;`. A page to a name needs `=`, or a first word that is an account. Such a name is unlikely, and the mark `;` is what the player means.

### D2: A comma after `afar` is optional

The two name patterns take `From afar(?:,? \([^)]*\))?, `. The text in the parentheses is free, so `to` and `To` both pass. The rule does not change, because its branch `From afar, ` already takes the line.

### D3: One more branch for the sent page

The rule takes `To \([^)]*\) you paged: '`. The name patterns do not, because the line has no sender.

## Risks / Trade-offs

- [The game changes its format again] → The line stays in `main`, and the player writes a rule.
- [A line of another person starts with `To (…) you paged: '`] → It gets `pages` and stays in `main`.

## Requirement map

| Requirement | Decision |
|---|---|
| Evennia gets a pose to the last accounts paged | D1 |
| The patterns of Evennia and AresMUSH find a sender | D2 |
| A default rule finds each page | D2, D3 |
| The commands in their TinyMUX form reach each live game | D1 |

## Reuse

- The script: `crates/mu-core/src/world/types/evennia/mux-page.lua`.
- The patterns: `crates/mu-core/src/world/types/evennia.toml`.
- The test helpers `lines_of`, `names_are` and `streams_are` in `crates/mu-cli/tests/`.
- The commands of `EVENNIA` in `crates/mu-server/tests/live_games.rs`.

## Invariants

None.

## Not covered

- A live test of the MUSH forms: the Evennia of the test does not send them.
- A sent page to one receiver with no parentheses, such as `To Bob you paged: 'hi'`. Nobody showed it.
- An account whose name starts with `:`, which Evennia would take as the receiver of the rewritten line.
