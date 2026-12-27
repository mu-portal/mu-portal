# Design

## Context

The rule `mux-channel` of `aresmush` leaves `<PM> ` alone with a negative lookahead. AresMUSH writes a channel line as a start marker, the channel name, an end marker, an optional title and the text. It writes the OOC talk of a room as `<OOC> ` and the pose.

## Goals / Non-Goals

**Goals:** the lines of the game that are no channel get only `main`.

**Non-Goals:** to tell a channel named `OOC` from the room.

## Decisions

### D1: The lookahead names each start that is no channel

The pattern starts with `^<(?!(?:PM|OOC|FS3|FS3Combat)>)`. Each name must be followed by `>`, so a channel `OOC-Help` stays a channel.

A rule of its own with `stop = true` for these starts is the other way. It adds a rule that `mu world show` lists and that a user can replace, for no gain.

## Risks / Trade-offs

- [A real channel with one of the four names loses its stream] → a rule of the user gives it back.

## Requirement map

| Requirement | Decision |
|---|---|
| A default rule finds each channel line | D1 |

## Reuse

- The lookahead of the rule `mux-channel` in `crates/mu-core/src/world/types/aresmush.toml`.
- The test helper `streams_are` in `crates/mu-cli/tests/world_config.rs`.

## Invariants

I1: A line of `aresmush` that starts with `<OOC> `, `<FS3> ` or `<FS3Combat> ` gets no `chan-` stream. Enforced: `crates/mu-core/src/world/types/aresmush.toml`. Test: `room_and_system_lines_of_aresmush`.

## Not covered

- A start that a plugin of another author adds: the source of the server does not hold it.
- A channel with one of the four names: the game writes its lines in the same form.
