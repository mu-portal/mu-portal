# Proposal

## Why

On AresMUSH, the OOC talk of a room has the form `<OOC> Name says, "…"`. The rule `mux-channel` of the type `aresmush` takes it as a line of a channel, so it gets `chan-ooc` and leaves a main output that omits `chan-*`. Issue #891 tracks this change, in Phase 2, and the change closes it.

## What Changes

- The rule `mux-channel` of `aresmush` takes no line that starts with `<OOC> `, `<FS3> ` (a roll) or `<FS3Combat> ` (a combat message), as it takes no `<PM> `.
- The guide of the configuration says which starts are no channel.

## Choices that the owner notices

- A game can have a channel named `OOC`. Its lines have the same form as the OOC talk of a room, so the room wins. A person with such a channel writes a rule. The same holds for a channel named `FS3` or `FS3Combat`.
- The lines that are left alone now count as IC lines, because they are in `main` only. So the search for IC lines and `/search-quote-open` show them, until `quote.exclude` names them.
- Only these exact forms are left alone. A channel `Ooc` still gets `chan-ooc`.
- Rolls and combat messages no longer go to `chan-fs3` and `chan-fs3combat`. A roll that the game also sends to a channel stays a line of that channel.
- A stored line keeps its streams, so old OOC lines stay in `chan-ooc`.

Not tested against a live game: the three forms come from the source of AresMUSH.

## Differences from the convention of the field

None.

## Not in this change

- Line starts that plugins of other authors add.
- The other built-in types.

## Documentation

The guide `guides/configuration.md` changes in the part on the rules `mux-page` and `mux-channel`, and the page `games/aresmush.md` points to that part. No command, verb or word changes. The change gets one change note of the kind Fixed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-config`: the requirement "A default rule finds each channel line" names the starts of AresMUSH that are no channel.

## Impact

`crates/mu-core/src/world/types/aresmush.toml`, one test of `mu-cli`, and the guide. No change of the API, the journal or a dependency.
