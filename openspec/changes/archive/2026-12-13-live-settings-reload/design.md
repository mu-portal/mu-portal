# Design

## Context

A reload gives a changed world to the engine through `Portal::add`, and its session holds the whole new settings until it has no connection (`Session::on_replace`). Only the hooks are taken at once. The framer of a connection is built at the connect and has no way to change. See proposal.md for the motivation.

## Goals / Non-Goals

**Goals:**

- The session decides what it applies, because only it knows what its connection uses.
- The server decides the text of the change line from the values of the files.

**Non-Goals:**

- An acknowledged replace. The server sends the settings and does not wait for the session.

## Decisions

### D1: The session copies the live fields and keeps the rest pending

`Settings` gains `world`, the `Arc<ResolvedWorld>` that `WorldSetup::into_settings` builds the settings from. `on_replace` copies into its settings each field that does not belong to the connection: the world, the framer factory, keepalive, anti-idle, line break, reconnect, rules, match size, names and handlers. It keeps the whole new settings in `pending`, so the next connect takes `login`, the secret, the transport and the login moment. With no connection it takes everything at once. The name settings keep the login name of the open connection, because the character did not change. The session publishes the line break and the names when they change.

Alternative: split `Settings` into two structs. It changes each place that reads a setting, and the branch below this one edits the same code.

### D2: A framer takes new settings through `Framer::retune`

`Tune` holds the character set, the columns and the rows. `TelnetSettings` holds one `Tune` in place of those three fields, so each value exists once. `retune` takes a `Tune` and gives the bytes to write. The default does nothing, so `LineFramer` ignores it. `TelnetFramer` changes its settings, sends the window size if NAWS is on, and sends a CHARSET request if the client side of CHARSET is on. RFC 2066 permits a request only after `WILL` and `DO`, permits one open subnegotiation, and tells the client to answer a server request that crosses its own. `subnegotiation` gains the arms for `ACCEPTED` and `REJECTED`. A rejection becomes an `Inbound::Message` with the name `telnet`, as a protocol error is, so no new event kind is needed. The contract of `retune` for each framer: it keeps the unfinished line.

Alternative: replace the framer. It loses the unfinished line and the state of the telnet options.

### D3: The session ends the captures when the rules differ

The table comparison that `ResolvedWorld::same_values` holds becomes `Rules::same_tables`, and `same_values` and the session both call it. `==` of `Rules` compares the layer of each rule too, so neither uses it. A difference calls `RuleState::reset`, which `RuleState::route` already requires for other rules.

Alternative: keep each capture until its end. The owner refused it (clarify.md, Q2).

### D4: A changed timer is set to now

A changed keepalive sets `last_keepalive`, and a changed anti-idle sets `last_anti_idle`, so the deadline formula counts from the reload. A timer with no change keeps its last time. A wait to reconnect ends through `down` when the new reconnect is off.

### D5: The session records `settings changed, applied`

The session asks `changes_from` (D6) of the new world against the world that it holds. If a live field differs, it records one echo event of the system, as `scripts changed, applied` does. It records it in each state, as that line does. A change of only the login, the address, the TLS or `autoconnect` is no live field, so it records nothing.

### D6: One comparison says what applied and what waits

`ResolvedWorld::changes_from(old)` is the one place that sorts the fields. It gives `live` (a field of the session differs), `autoconnect` (it differs) and `waits` (which of `host`, `port`, `tls` and `login` differ). It holds the field-by-field destructure. A world with the same id has no change when `changes_from` gives the default `Changes`. `autoconnect` is not a field of a session, so it is neither live nor waiting. The scripts and the type chain do not count, as before.

`WorldChange::Changed` and `AddChange::Changed` carry it. The server clears the waiting fields when the world is `disconnected` or `reconnecting`. `WorldChange` of the API gains `waits` (field 3, repeated string) and `applied` (field 4, bool). `applied` is `live`. `mu` writes `<id>: changed, applied` with no waiting field, and else names the waiting fields, after `applied` when `applied` is set.

The server compares with the values of the files that it applied before, not with what the connection uses. A later reload that does not touch `host` does not name it again.

Enforced by tests: each rule of D1 to D6, through the scenarios of the specs.

## Risks / Trade-offs

- [A line in flight in the old character set decodes wrong] → Only the lines of one round trip. The journal line marks the change.
- [A game that never answers a request blocks a later request on that connection] → mu still uses the set of the file.
- [TinyMUX before its fix of bug 2298 cannot read UTF-8 after CHARSET on unsigned-char hosts] → The same as at a connect today. This change adds no new case on x86-64.
- [The branch below edits the same files] → Rebase on each push of that branch (task 5.1).

## Requirement map

| Requirement | Decision |
|---|---|
| A reload applies the settings of a changed world | D1, D2 |
| A changed idle timer counts from the reload | D4 |
| A reload that turns reconnect off ends the wait | D4 |
| A reload records the applied settings | D5 |
| A change of the rules ends each capture | D3 |
| The telnet framer takes new settings on an open connection | D2 |
| The telnet framer asks the game for a new character set | D2 |
| A reload prints each change of a world | D6 |
| An add or a remove of a world that the engine still has | D6 |

## Reuse

- `Tune` and `Framer::retune`: the default method of `Framer::mark` in `crates/mu-core/src/framer.rs`.
- `ResolvedWorld::changes_from`: takes over the field-by-field destructure of `same_values` in `crates/mu-core/src/world/mod.rs`.
- `Rules::same_tables`: the table comparison of the same function, moved to `crates/mu-core/src/rules.rs`.
- The journal line: the constant `SCRIPTS_APPLIED` in `crates/mu-core/src/session.rs`.
- The binary tests: the helpers for a fake game and a reload that `crates/mu-cli/tests/world_reload.rs` and `crates/mu-cli/tests/script_watch.rs` hold move to `crates/mu-cli/tests/support/mod.rs`, and `crates/mu-cli/tests/live_settings.rs` (new) uses them from there.
- The CHARSET request and answers: the codes of `crates/mu-core/src/telnet.rs`.

## Invariants

- I1: A reload closes no open connection. Enforced: `crates/mu-core/src/session.rs`. Test: each scenario of `crates/mu-cli/tests/live_settings.rs` (new) reads its result on the first connection of the game.
- I2: The login, the secret, the transport and the login moment of an open connection stay those of its connect. Enforced: `crates/mu-core/src/session.rs`. Test: the scenarios "A connected world with a new port" and "A new login waits".
- I3: A retune keeps the unfinished line. Enforced: `crates/mu-core/src/framer.rs`. Test: a property test in `crates/mu-core/tests/telnet_framer.rs` for both framers.
- I4: At most one CHARSET request of the framer is open. Enforced: `crates/mu-core/src/framer.rs`. Test: the scenario "A change while a request is open" and a property test over random retunes and game answers in `crates/mu-core/tests/telnet_framer.rs`.

## Not covered

- A rejection of a request after the connection dropped: no event, because the framer is gone.
- The character set of lines that the game sent before it read the request.
- A game that answers `ACCEPTED` with a set other than the requested one: mu keeps the set of the file.
- A world that drops between the state that the server reads and the replace of the session: the line can name a field as waiting although the next connect takes it.
- A field that waits and that a later reload does not change: that reload does not name it.
- A `mu` that talks to a server of an older build: the project supports no mix of builds before its first release.
