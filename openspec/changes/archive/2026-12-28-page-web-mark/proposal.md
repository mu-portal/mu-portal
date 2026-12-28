# Proposal

## Why

AresMUSH writes `[Web]` after a person of a page who is only on the web portal. A name of a page list keeps that mark, so it is no name of a player, and a pane with a tab for each person gives the person no tab. Issue #975 tracks this bug, in Phase 2, and the change closes it.

## What Changes

- A name of a page list loses a last part in `[...]`, as it loses one in `(...)` or `<...>`.
- The guide of the configuration names the third form.

## Choices that the owner notices

- The rule holds for each game type, not only for `aresmush`. A name with such a part gave no name before, so no name that mu found before changes.
- Only the last part goes, as with the two other forms. AresMUSH writes at most one mark after a name.
- The page names are not stored, so a stored page gets the name when the server sends it again.

Not tested against a live game: the marks come from the source of AresMUSH.

## Differences from the convention of the field

None.

## Not in this change

- The name patterns and line rules of the built-in types. No name pattern of `aresmush` reads a name from a room, `where` or channel line, which also carry the mark.
- A mark that a game words with a comma.

## Documentation

The guide `guides/configuration.md` changes in the part on the page patterns. No command, verb or word changes. The change gets one change note of the kind Fixed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `player-names`: the requirement "The names of a page come from each group of the match" also removes a text in square brackets.

## Impact

`crates/mu-core/src/player_names.rs`, one test of `mu-cli`, the guide and a change note. No change of the API, the journal or a dependency.
