# Design

## Context

See proposal.md for the reasons. This part states only what shapes the approach.

- `crates/mu-client/src/lib.rs` is one file. `PortalClient` holds a `SharedHttp2Connection` that `Http2Connection::lazy_unix` makes. So the type of the client names the Unix socket.
- The model of the terminal client is a pure state machine. It takes a message and returns effects, and the run loop does the IO. Its tests need no server.
- The model owns three rules of the connection today. The field `sends` in `crates/mu-tui/src/model.rs` is the queue of the sends. The fields `latest_hash`, `config_failures` and `config_retry` are the retry of the configuration fetch. `crates/mu-tui/src/run.rs` holds the time limit and the refusal codes.
- `crates/mu-cli/src/client.rs` and `crates/mu-cli/src/reached.rs` call `mu_tui::timed` and `mu_tui::config::fetch`.
- The crate `connectrpc` takes a connector of the caller. `Http2Connection::lazy_with_connector` runs HTTP/2 over any stream of bytes that the connector gives. This fact is checked against the source of the pinned version.
- A later crate holds the screen rules with no terminal. It will hold the same rule types as the model of the terminal client does after this change.

## Goals / Non-Goals

**Goals:**

- Each rule of the connection is in `mu-client`, in one place, with a type of its own.
- The type of the client names no transport.
- The model of the terminal client stays pure, and its tests still need no server.
- The texts that the user reads stay the same, except for the one new notice.

**Non-Goals:**

- A second transport that ships. The seam is ready for it, and no code of it is here.
- A task of its own in `mu-client` that sends for a client with no model. No client of this change needs one.
- Message types of `mu-client` in place of the `mu-proto` types.
- A change of the API or of the server.

## Decisions

### D1: The layers, and what enforces each edge

The decision page "Client layers" holds the layer table of the proposal and these rules.

| Rule | What enforces it |
|---|---|
| A crate is the unit of a layer, and each edge is in `ALLOWED_EDGES` | The test `real_workspace_has_no_violation` in `crates/mu-cli/tests/workspace_boundary.rs` |
| `mu-client` names no crate of a network transport | `ALLOWED_CRATES` in the same file, and the new test `client_to_rustls_fails` |
| A trait is only at a seam where more than one implementation ships | Review alone |
| A layer gives types for each error and each identity | Review alone, through the rule "An identity is a type" of the Contributing page for the workspace |
| A layer does not call the layer above it | `ALLOWED_EDGES`, because a crate cannot name a crate above it |
| Each network transport is a crate of its own | `ALLOWED_CRATES`, because the list of `mu-client` holds no TLS, tailnet or iroh crate |

`ALLOWED_CRATES` is an allowlist. So a new crate in `mu-client` needs an edit of the test file, and a reviewer sees it.

Alternative: a tool that reads the source and checks the layers, in the style of ArchUnit. It adds a tool for a rule that the crate graph already holds, so the design does not use one.

### D2: The transport is a trait that opens a stream of bytes

The trait `Transport` in the new file `crates/mu-client/src/transport.rs` has one method. `open` gives a future of one stream of bytes, or an IO error. The stream is a boxed value that reads and writes as the Tokio traits state. So the trait works behind `dyn`, and no caller needs a type parameter.

`mu-client` runs HTTP/2 over the stream. It gives `connectrpc` a connector that calls `open`, through `Http2Connection::lazy_with_connector`. The authority of each request stays `http://localhost`.

This needs two crates that are in the lock file already, as dependencies of `connectrpc`: `tower-service` for the trait of the connector, and `hyper-util` for the adapter from a Tokio stream. Both enter `[workspace.dependencies]` and the list of `mu-client` in `ALLOWED_CRATES`. The adapter of `hyper-util` is not checked against its documentation yet, so a task reads it first.

The Unix socket is the one implementation, `UnixTransport`, in the same file.

Alternatives:

- The seam at the level of an HTTP request, which is the trait `ClientTransport` of `connectrpc`. Each transport then carries HTTP/2 and names `connectrpc`. The client then also needs a type parameter, which each caller repeats.
- An enum of the transports in `mu-client`. The crate then names the TLS library, the tailnet library and iroh, and each client carries them all.

A stream of bytes is the smallest contract that a Unix socket, a TLS connection, a tailnet connection and an iroh stream share.

The contract tests are in the new file `crates/mu-client/src/transport/contract.rs`, behind the feature `contract`. They follow `crates/mu-fake-server/src/contract.rs`: a macro `transport_contract!` takes a setup that gives a transport and its peer. The tests of the contract:

| Test | What it holds |
|---|---|
| `bytes_arrive_in_order` | Bytes arrive in the order of the writes, in both directions |
| `nothing_listens_fails` | An open with no peer fails with an error |
| `opens_again_after_a_close` | An open after a close gives a new stream |
| `two_streams_stay_apart` | Two streams of one transport carry their own bytes |

`UnixTransport` runs them in `crates/mu-client/src/transport.rs`. A later crate of a transport turns the feature on as a dev-dependency and runs the same macro.

### D3: The client stays one concrete type

`PortalClient::over` takes any transport. `PortalClient::unix` stays as a short form of `PortalClient::over(UnixTransport::new(path))`. The type has no type parameter and no trait over it.

The file `lib.rs` becomes modules: `error.rs`, `transport.rs`, `client.rs`, `limit.rs`, `events.rs`, `sends.rs` and `config.rs`. `lib.rs` keeps the public names that exist today, so a caller changes only where a type changes.

### D4: The error is an enum with three kinds

`ClientError` in the new file `crates/mu-client/src/error.rs` has three variants: `Refused`, `Failed` and `NoAnswer`. `Refused` holds a `Refusal`, which is an enum of the five refusal codes, and the message. `Failed` holds a `Code`, which is an enum of the other codes of the protocol, and the message. `NoAnswer` holds the limit.

`mu-client` defines the two code enums itself. The type of `connectrpc` does not appear, because `mu-tui` gets no crate of the wire format.

The method `reason` gives the text that a person reads. It replaces `reason_of` and the list `REFUSALS` of `crates/mu-tui/src/run.rs`. `control_error` stays in `mu-tui`, and it matches on the variant.

The `Display` text of `Refused` and `Failed` stays `<code>: <message>`. The text of `NoAnswer` is `the server gave no answer in <n> s`, which is the text of `within` today.

Alternative: one struct with a code enum and a method `is_refusal`. A caller can then forget the check. With two variants, a `match` must name both.

### D5: The client applies the time limit

`PortalClient` holds a limit, and each call that gives one answer runs under it. The default is `CALL_LIMIT`, 30 seconds, which moves from `crates/mu-tui/src/run.rs` to the new file `crates/mu-client/src/limit.rs`. `with_limit` sets another limit, and `without_limit` sets none.

The function `within` puts one future under a limit. If the limit ends first, it gives `ClientError::NoAnswer`. A caller uses it for several calls under one limit. `crates/mu-cli/src/client.rs` and `crates/mu-cli/src/reached.rs` do that with `connect_wait`, on a client with no limit of its own. They keep their own texts for a wait that ended.

The open of a stream is not under the limit of a call. The connection of `connectrpc` has its own limit for the start of a connection, and the resume tries again by itself.

`mu-tui` keeps the ends of its texts, such as `, so the game can have the line or not`. If the error is `NoAnswer`, it adds them.

The limit is a Tokio timeout in the client. The alternative is the deadline of the protocol, which the server also reads. That changes what the server does with a late call, so this change does not use it.

### D6: The queue of the sends is a type with no IO

`Sends` in the new file `crates/mu-client/src/sends.rs` is a state machine. It does no IO and starts no task.

| Call | What it gives |
|---|---|
| `add(world, texts)` | The send to make now. If a send of the world is with the server, it gives none |
| `answered(id, answer)` | The next send of the world, or the sends that it gives back, or nothing for an identity that it does not hold as released |
| `lost()` | The sends that waited behind a released send, by world and in order |
| `waiting(world)` | The count of the sends that wait behind the released send |

A `Send` holds its `SendId`, its world and its text. `SendId` is a number that the queue counts up. `PortalClient::send` takes a `Send` and gives a `SendAnswer`: taken, or refused with a `ClientError`. A send with no answer in time is refused with `NoAnswer`.

The model of the terminal client holds one `Sends` in place of its field `sends`. `Effect::Send` holds a `Send`, and `Reply` holds the `SendId` and the `SendAnswer`. The functions `enqueue`, `next_send` and the queue parts of `on_reply` and `return_waiting` in `crates/mu-tui/src/update.rs` go. The model keeps `put_back`, the notices and the count in the top row, because they are what it shows.

Alternatives:

- A task inside the connection that owns the queue and sends by itself, with the answers as events. A client then cannot get the order wrong. But the model tests of the terminal client then need a server. The client also holds a second copy of each text for the editor. And a hidden task decides the time of each send.
- The queue stays in `mu-tui`. Each new client then copies it.

The later crate of the screen rules holds a `Sends` in the same way. If a client with no model needs the order, a small task around `Sends` can be added then.

### D7: The retry of the configuration fetch is a type with no IO

`ConfigFollow` in the new file `crates/mu-client/src/config.rs` holds the newest store hash, the applied hash, the count of the failures and whether a wait runs.

| Call | What it gives |
|---|---|
| `applied(hash)` | Nothing. It records the hash of the applied configuration |
| `hash(hash)` | If the configuration is stale, a fetch |
| `fetched(hash)` | Whether the reply is of the newest hash, so the client applies it |
| `failed()` | Whether to report the failure. If no wait runs, also the wait before the next fetch |
| `wait_ended()` | If the configuration is still stale, a fetch |

The waits come from `backoff`, which is in `mu-client` already. The model of the terminal client holds one `ConfigFollow` in place of its three fields. It maps each answer to its effects and its notice.

`crates/mu-cli/src/client.rs` makes the first fetch with `PortalClient::client_config`, as `crates/mu-cli/src/config_verb.rs` does. `fetch` in `crates/mu-tui/src/config.rs` becomes private to the crate.

Alternative: a stream in `mu-client` that watches the hash, fetches and tries again by itself. It fits `events`, but it moves a timer out of the model. The tests of the retry then need a server or a paused clock.

### D8: The event stream takes a position and names the cause of a loss

`events` takes an optional `Position`, which holds a `JournalId` and the number of the last event that the caller read. `ClientEvent::Reset` holds a `JournalId` in place of a string. The resume in `mu-client` starts with the position. So the rules of `hello` decide between a resume and a start from the first event, as today.

`ClientEvent::Lost` holds a `LostCause`: `Ended` for an end with no error, or `Failed` with the `ClientError` of the stream. The resume gives one `Lost` for each stream that ends. A failed open gives none, as today.

The terminal client still passes no position. The position is for a client that keeps its lines across a restart.

### D9: The terminal client shows the cause in a kept notice

The branch of `ClientEvent::Lost` is in `crates/mu-tui/src/update.rs`. If `model.lost` is false, the branch adds the notice. It then sets `model.lost`. So one loss gives one notice until a resume or a reset. The notice is a kept notice of the client, of the level error, so it comes back after a reset clears the panes. The hint about the sends that went back to the editor stays as it is.

### D10: A source rule holds the edge from `mu-cli` to `mu-tui`

`crates/mu-cli/tests/source_rules.rs` gets one rule. The source of `mu-cli` names only `mu_tui::run`, `mu_tui::system_ms` and `mu_tui::layout_file`. The scan reports each other path that starts with `mu_tui`. The rule is an allowlist, so a new use of `mu-tui` in `mu-cli` needs an edit of the test.

`mu-tui` no longer exports `timed`, `within`, `CALL_LIMIT`, `reason_of` and `reply_of`. The compiler then also refuses the old names.

### D11: The documentation follows in the same change

- The new decision page `docs/src/content/docs/decisions/client-layers.md` holds D1 to D3 and the alternatives.
- `docs/src/content/docs/decisions/terminal-client-architecture.md` and `docs/src/content/docs/architecture/terminal-client.mdx` say where the queue and the retry are.
- `docs/src/content/docs/contributing/workspace.md` loses two entries of the last column of the part "Seams".
- `architecture/target.c4` marks the transport layer as built, and the description of the connection loses "the full form is planned".
- A change note names the new notice.

Review alone enforces the content of these pages.

## Risks / Trade-offs

- [The tests of the model name `Reply` and `Effect::Send` in many places] → The new forms change each of them. The change is mechanical. One task changes the helpers in `crates/mu-tui/tests/support/mod.rs` first, so that most tests change in one place.
- [The split of #294 touches the same field of the model] → #291 is first in the plan. A comment on #294 says that its sub-model `session` waits.
- [The queue ignores a reply for a send that it does not hold] → The model puts such a text back into the editor today. Each send gets one reply, and its entry stays until that reply, so the case cannot occur. The part "Not covered" names it.
- [The connector adds two direct dependencies] → Both are in the lock file through `connectrpc`. Their versions follow the lock file.
- [A server that restarts often gives many notice lines] → One loss gives one line. The owner chose the notice in clarify.md.

## Requirement map

| Requirement | Decision |
|---|---|
| The sends of one world go in order | D6 |
| A send has an identity | D6 |
| A refused send returns the sends behind it | D6 |
| A lost stream returns the sends that wait | D6 |
| A call has a time limit | D5 |
| An error names its kind | D4 |
| A refusal shows the message of the server | D4 |
| The configuration fetch tries again | D7 |
| The event stream starts from a position | D8 |
| A lost stream names its cause | D8 |
| A transport opens a stream of bytes | D2, D3 |
| The client library names no network transport | D1 |
| The verbs take the client rules from the client library | D10 |
| A lost stream gives a notice with its cause | D9 |
| The sends to a world go in order | D6 |

## Reuse

- The transport trait and its contract follow the game transport of `crates/mu-fake-server/src/contract.rs`, with a macro and a setup. The feature gate follows `crates/mu-core/src/secret.rs`. New files: `crates/mu-client/src/transport.rs` (new) and `crates/mu-client/src/transport/contract.rs` (new).
- The connector uses `Http2Connection::lazy_with_connector` of `connectrpc`, as `crates/mu-client/src/lib.rs` uses `lazy_unix` today. No code of HTTP/2 is new.
- The error enum takes the code names from `connectrpc` through their text, as `ClientError` in `crates/mu-client/src/lib.rs` does today. New file: `crates/mu-client/src/error.rs` (new).
- The time limit moves `timed` and `within` from `crates/mu-tui/src/run.rs` to `crates/mu-client/src/limit.rs` (new). It uses the Tokio timeout, as the old code does.
- The queue moves the logic of `enqueue`, `next_send`, `on_reply` and `return_waiting` from `crates/mu-tui/src/update.rs` to `crates/mu-client/src/sends.rs` (new).
- The retry moves `config_failed` and `config_stale` from `crates/mu-tui/src/update.rs` to `crates/mu-client/src/config.rs` (new). It keeps `backoff` of `crates/mu-client/src/lib.rs`.
- The resume and the watch move from `crates/mu-client/src/lib.rs` to `crates/mu-client/src/events.rs` (new). The client moves to `crates/mu-client/src/client.rs` (new). The only new logic is the position and the cause.
- The new source rule follows the rules of `crates/mu-cli/tests/source_rules.rs`, which scan tokens and keep an allowlist.
- The new boundary test follows `tui_to_connectrpc_fails` in `crates/mu-cli/tests/workspace_boundary.rs`.
- The tests against a server use the relay and the rig of `crates/mu-cli/tests/resume.rs` and `crates/mu-cli/tests/support/process.rs`. New file: `crates/mu-cli/tests/client_library.rs` (new).
- The decision page follows the form of `docs/src/content/docs/decisions/terminal-client-architecture.md`. New file: `docs/src/content/docs/decisions/client-layers.md` (new).

## Invariants

- I1: At most one send of a world is released and not answered. Enforced: `crates/mu-client/src/sends.rs` (new). Test: `one_send_of_a_world_is_released`, a property test.
- I2: Each send that a client adds ends in exactly one way: the server took it, or the queue gave it back. Enforced: `crates/mu-client/src/sends.rs` (new). Test: `each_send_ends_one_time`, a property test.
- I3: The sends of one world leave the queue in the order of the adds. Enforced: `crates/mu-client/src/sends.rs` (new). Test: `sends_of_a_world_keep_their_order`, a property test.
- I4: No two sends of one queue have the same identity. Enforced: `crates/mu-client/src/sends.rs` (new). Test: `identities_do_not_repeat`, a property test.
- I5: No wait of the configuration retry is longer than 5 seconds. Enforced: `crates/mu-client/src/config.rs` (new). Test: `each_failure_waits_longer`.
- I6: At most one wait of the configuration retry runs. Enforced: `crates/mu-client/src/config.rs` (new). Test: `one_wait_at_a_time`.
- I7: The event stream gives no event with a number at or below the last one. Enforced: `crates/mu-client/src/events.rs` (new). Test: `resume_after_cut_connection` in `crates/mu-cli/tests/resume.rs`.
- I8: `mu-client` depends on no crate outside its list in `ALLOWED_CRATES`. Enforced: `crates/mu-cli/tests/workspace_boundary.rs`. Test: `real_workspace_has_no_violation`.
- I9: The source of `mu-cli` names only the three allowed parts of `mu-tui`. Enforced: `crates/mu-cli/tests/source_rules.rs`. Test: `source_of_mu_cli_keeps_its_rules`.

## Not covered

- A second transport that ships. The contract tests run against the Unix socket transport alone. One test uses a transport of its own, which opens a Unix socket, to prove that the client takes any transport.
- A reply for a send that the queue does not hold as released. Each send gets one reply, so the case cannot occur, and the queue changes nothing for it.
- What the server does with a call after the limit ended. The server can still do the work, and the texts of the terminal client say so today.
- The open of the event stream and of the watch has no limit of `mu-client`. The connection of `connectrpc` limits the start of a connection.
- The queue of the sends across a restart of the client. The queue is in memory, as today.
- A position of a journal that dropped its oldest events. The stream then gives the events that the journal still holds, as a resume does today.
