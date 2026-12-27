# Design

## Context

The rule `mux-page` of `evennia` takes each of the MUSH forms but `To (…): `. `names.pages` of the type holds only the two stock forms of Evennia. The first pattern of `names.pages` that matches decides, and each group of it gives a list of names.

## Goals / Non-Goals

**Goals:** each page in a MUSH form is in `pages` and names its persons.

**Non-Goals:** a sender of more than one word in a pose.

## Decisions

### D1: The rule takes `To (…): ` with the sent form `To (…) you paged: `

One alternative of the pattern of `mux-page` covers both: `To \([^)]*\)(?: you paged: '|: )`. A line such as `To (Bob) you bow.` has neither end, so it stays in `main`.

### D2: The page patterns have the shape of those of `tinymux`

`tinymux` holds patterns for `Long distance to ` and `From afar, `. `evennia` takes their shape, and adds the list in parentheses before or after the comma of `From afar`, which its sender patterns already read. One pattern for a sender before ` pages: ` comes first, so a sender with a space in the name is whole.

The other way is `extends = "tinymux"`. It would give `evennia` the channel forms, the scripts and the quote settings of another server.

## Risks / Trade-offs

- [A game prints room speech as `To (…): `] → a rule of the user with `stop = true` keeps it out of `pages`.

## Requirement map

| Requirement | Decision |
|---|---|
| The type evennia takes each page in a MUSH form | D1, D2 |

## Reuse

- The patterns of `names.pages` in `crates/mu-core/src/world/types/tinymux.toml`.
- The sender patterns of `crates/mu-core/src/world/types/evennia.toml`.
- The test helpers `streams_are` and `pages_of` in `crates/mu-cli/tests/world_config.rs`.

## Invariants

I1: A line of `evennia` that starts with `To (<name>) ` and has neither `: ` nor ` you paged: ` after it is no page. Enforced: `crates/mu-core/src/world/types/evennia.toml`. Test: `lines_that_are_not_pages_on_evennia`.

## Not covered

- A sender of a pose with a space in the name: no mark ends the name.
- A name that holds `:`: the forms end the list at this character.
- An alias in parentheses in the list of `Long distance to ` or of `From afar (…), `: the list ends at its `)`, so the line names nobody.
- A pose in the form `From afar, ` that holds ` pages: `: it reads as a page with text, as the sender pattern of the type reads it.
- The other receivers of `From afar, Bob pages (Aria, Carol).`, a page with no text: `tinymux` names only the sender too.
