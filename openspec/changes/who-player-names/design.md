# Design

## Context

The server finds names when it sends an event (`NameFinder`, one for each stream of a client), and the client keeps them by world. The session records each line with its streams, after hooks and rules. See proposal.md - Why.

## Goals / Non-Goals

**Goals:** one parser of a reply that the session and the name finder share; no stored names.

**Non-Goals:** removal of a name when its player leaves; a mapping of Evennia accounts to characters.

## Decisions

### D1: `names.who` is part of `Names`
The five fields live in `Names`, so they reach the session and the finder through `NameSettings` with no new session setting. A merged world holds all of `command`, `first`, `row` and `last`, or none. Alternative: a table of its own at the top of a layer; rejected, because every other source of names is in `names`.

### D2: One block reader for the session and the finder
A small state machine takes a plain line and a time and says: first line, row with or without a name, last line, or outside. It holds the limits: the first line is line 1 of 500, and a line at exactly 10 seconds is still in the reply. It needs no timer: a line checks the deadline, and so does a new request, which drops a pending command past it. The finder uses the time of the event, so a replay gives the same names, and the session uses its own clock. The rule capture of `crates/mu-core/src/rules.rs` does not serve: it is tied to a rule id and its stream names, has no time limit and takes no name from a row, so only a counter would be shared. The guarded match of a name pattern in `crates/mu-core/src/player_names.rs` becomes one function that both call, so the policy of a slow or failed match exists once. The session uses one for a pending command to set streams. The finder uses one for each world, so a typed reply gives names too. Alternative: names from the stream `__player_names` alone; rejected, because a typed reply stays in `main`.

### D3: The session keeps the pending command in the live phase
It holds its own copy of the patterns, so a new configuration cannot change them in a reply. A disconnect drops it with the phase. The command goes out after the login line and is recorded as an `Input` of the system, which the client already shows as the echo of `sent` with no `*` mark. A reply line skips the game hooks and the rules.

### D4: Internal streams
`StreamName::new` already refuses a name that starts with `_`, so the configuration and the captures of rules refuse it with no new code. A hook hands over built names, so `RuleState::hooked` also refuses each name that starts with `__`. `StreamName` gets the one constant `__player_names`, one constructor for stored names that accepts it, which the reader of the wire and of the journal both use, and one method that says that a name is internal, which the glob and the client use. A glob does not match a name that starts with `__` unless it is that name. The client drops internal streams from the notice of a missing output and from the `*` mark.

### D5: A new call and a new event field
`RefreshPlayerNames(world)` goes to the portal as a new command, so it follows the path of `Connect`. `Event.listed_names` carries the names of rows, so the client can rank them. Alternative: a kind for each name in `player_names`; rejected as a larger change for the same result.

### D6: The client keeps two ranks
`KnownNames` marks each name as met or listed. Completion gives met names first. A met name stays met, and a listed name that is then met becomes met. At 1000 names, the oldest listed name goes before any met name.

A fake world (`mu server --fake-world`) keeps the TinyMUX list with `auto` off, because its game has no list of players.

### D7: Defaults come from the source of each server
Each type file sets `names.who` from the format strings of the server. Each fixture of a stock reply in the tests is written from those strings, not from a live game.

## Risks / Trade-offs

- [A wrong last pattern hides game text] → 500 lines and 10 seconds end the reply, and the journal keeps every line.
- [A typed `WHO` sent just before the hidden one answers first] → its reply is hidden and the hidden one shows. Both hold the same list.
- [A game whose login failed] → the command goes to the login screen, where MUSH servers answer `WHO` too.
- [A line of another player that looks like the first line] → the same limits apply.

## Requirement map

| Requirement | Decision |
|---|---|
| A world describes the list of its game | D1 |
| mu asks for the list after a connect | D3 |
| The reply of a hidden command goes to an internal stream | D2, D3 |
| A reply has limits | D2 |
| The client can ask for the list again | D3, D5 |
| The rows of a list give names | D2, D5 |
| Names of a list rank after met names | D6 |
| The built-in types describe their lists | D7 |
| An internal stream belongs to mu | D4 |

## Reuse

- The block reader `crates/mu-core/src/who.rs` (new) calls the guarded pattern match of `crates/mu-core/src/player_names.rs`. It does not reuse the capture of `crates/mu-core/src/rules.rs` (D2).
- The check of `names.who.row` shares the compile and group 1 check of `names.patterns` in `crates/mu-core/src/world/check.rs`.
- The table follows `Names` in `crates/mu-core/src/world/names.rs` and its checks in `crates/mu-core/src/world/check.rs`.
- The send after the login follows the anti-idle line in `crates/mu-core/src/session.rs`.
- The client command follows `connect` in `crates/mu-tui/src/registry.rs`.
- The call follows `Connect` in `crates/mu-server/src/service.rs` and `crates/mu-proto/proto/mu/v1/portal.proto`.
- The two ranks extend `crates/mu-tui/src/names.rs`.

## Invariants

- I1: Only mu puts a line in a stream that starts with `__`. Enforced: `crates/mu-config/src/stream.rs`, `crates/mu-core/src/rules.rs`. Test: the scenarios of a rule, of a hook and of a capture.
- I2: A reply holds at most 500 lines, the first line included, and a command waits at most 10 seconds for its first line. Enforced: `crates/mu-core/src/who.rs` (new). Test: unit tests of the reader.
- I3: A line outside a reply keeps the streams and hooks that it had. Enforced: `crates/mu-core/src/session.rs`. Test: the scenario of a hidden reply between other lines.

## Not covered

- A game with a changed `WHO` format: the user sets `names.who`.
- A reply that a pager or a prompt splits into two blocks: only the first block is read.
- A row whose name is cut by the column width of the server: the cut name is offered.
- An Evennia `whisper` to an account name whose character differs.
