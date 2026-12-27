# Proposal

## Why

An Evennia game can use the MUSH page forms in its own code. On a world of the type `evennia`, a pose paged to several people, `To (Ann, Bob): Carl waves.`, gets only `main`, and most pages in a MUSH form get no tab for their persons. Issue #745 tracks this change, in Phase 2, and the change closes it.

## What Changes

- The rule `mux-page` of `evennia` also takes `To (<names>): `.
- `names.pages` of `evennia` finds the persons of `To (…)`, `To (…) you paged: `, `Long distance to …: ` and `From afar …`.
- The table of page forms in the guide of the configuration names the new form.

## Choices that the owner notices

- A line that starts with `To (…): ` is a page. A game that uses this form for speech to some people in a room writes a rule of its own with `stop = true`.
- The tabs of a received page are those of each listed person and of the sender. The own character gives no tab.
- The sender of a pose in the form `From afar, ` is one word, because no mark ends the name.
- A stored line keeps its streams. Page names are not stored, so a stored line that already is in `pages` gets its tabs.

Not tested against a live game: stock Evennia sends none of these forms, and no test game holds the code that does.

## Differences from the convention of the field

None.

## Not in this change

- The other built-in types.
- A change of the model, the API or the journal.

## Documentation

The guide `guides/configuration.md` changes in the table of page forms. No command, verb or word changes. The change gets one change note of the kind Fixed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-config`: a new requirement, so the type `evennia` takes each page in a MUSH form and finds its persons.

## Impact

`crates/mu-core/src/world/types/evennia.toml`, two tests of `mu-cli`, and the guide. No change of the API, the journal or a dependency.
