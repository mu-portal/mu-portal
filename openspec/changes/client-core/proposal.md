# Proposal

## Why

Rules that each client needs are in the terminal client, and `mu-client` is thin. `mu-cli` already takes two of these rules from `mu-tui`. A native app will be the next client, and it reaches the rules through a generated binding. Without this change, each new client copies the rules. #291 tracks this change.

This change is the first of three that give mu a client core with no terminal. The second is the split of the model, #294. The third moves the screen rules with no terminal into their own layer, #570.

## What Changes

The layers of a client, from the wire to the screen:

| Layer | Crate | What it owns | Its form |
|---|---|---|---|
| Wire | `mu-proto` | The messages and the service | Generated code |
| Transport | `mu-client` | How a client reaches a server | A trait, because more than one transport will ship |
| Connection | `mu-client` | The rules of the connection | One concrete type |
| Screen rules | A later crate, #570 | The worlds, the focus and the panes | One concrete type |
| View | `mu-tui`, and later the native app | What a person sees and types | One for each client |

This change makes the transport layer and the connection layer. The rules of the layers:

- A crate holds one or more whole layers. The table `ALLOWED_EDGES` holds each edge between two crates.
- A trait is only at a seam where more than one implementation ships. Each other layer is a concrete type.
- A layer gives the layer above it types of its own for each error and each identity. It does not give strings to compare.
- A layer does not call the layer above it. It gives events to a caller that asks for them.

The changes in `mu-client`:

- `mu-client` owns the order of the sends of one world, as a queue type with no IO. The queue releases a text only after the server answered the text before it. A world that waits does not delay another world.
- A send has an identity of its own type. The reply to a send names that identity, not the text.
- `mu-client` owns the time limit of a call. It owns the retry of the configuration fetch, as a type with no IO.
- The error of a call holds its code as an enum. A refusal for what the user asked is one variant, and a failed call is another.
- `events` takes the sequence number to start from. A caller that kept a number resumes after it.
- `Lost` holds its cause.
- The transport is a trait in `mu-client`. It opens a stream of bytes, and `mu-client` runs HTTP/2 over that stream. The Unix socket is its one implementation in this change. Contract tests take each implementation of the trait.
- `mu-client` names no crate of a network transport. A later network transport is a crate of its own.
- `mu-client` makes a span for each call and for each open of a transport. It counts the lost streams and the calls with no answer. It uses `tracing`, as `mu-core` does. The export from the process of a client and the trace context to the server stay with #579.
- The client stays a concrete type with no trait over it. The model takes messages and returns effects, so its tests need no client.

The changes in the other crates:

- The model of `mu-tui` holds the queue type and the retry type of `mu-client`. It keeps what it shows of a send that waits. It takes the order, the time limit and the refusals from `mu-client`.
- `mu-cli` imports no client rule from `mu-tui`. A source rule test enforces this with a list of the parts of `mu-tui` that `mu-cli` can name.

What you notice:

- When the event stream ends, a notice line names the cause, one time for each loss: `the client lost the server: <cause>`. The line stays in the notices. The top row still shows `disconnected`.
- Each other text of the terminal client and of the verbs stays the same. A late call still reads `the server gave no answer in 30 s`.
- The time limit of a call stays 30 seconds, and `connect_wait` does not change.
- The waits between two tries stay the same: from 100 milliseconds, twice as long each time, to at most 5 seconds. One case changes: a failure while a wait runs no longer makes the next wait longer.

Differs from the convention of the field: a generated client of an RPC service is thin, and each program holds its own order and retry rules. Here one crate holds them for each client.

Not tested: no new case needs a live game. No test covers a network transport, because this change ships only the Unix socket transport.

Not in this change:

- Message types of `mu-client`. The messages of a reply stay the types of `mu-proto`. The layer of the screen rules makes its own types for the binding, so a second set here converts each message twice.
- The screen rules with no terminal, and the binding for a native app. #570 holds them.
- The split of the model, #294.
- A transport over a network, the caller of a request and its scope. #296 holds them.
- The pairing of a device.
- The use of `mu_tui::layout_file` in `mu-cli`. It writes a layout file, and it is not a rule of the connection.

The open points of the draft, and where each answer is:

- The cause of a lost stream shows in a notice line. The owner chose it in clarify.md.
- `mu-client` keeps the message types of `mu-proto`. `mu-tui` keeps its edge to `mu-proto` in this change.
- The transport trait opens a stream of bytes. The decision D2 of design.md holds the reason.

## Capabilities

### New Capabilities

- `client-connection`: the rules of the connection that each client follows. It covers the order of the sends of one world, the time limit of a call and the retry of the configuration fetch. It also covers the resume of the event stream from a sequence number, and the cause of a lost stream.

### Modified Capabilities

- `terminal-client`: a new requirement gives a notice line with the cause of a lost stream. The requirement "The sends to a world go in order" keeps the keys and the editor, and it takes the order from `client-connection`.

## Impact

- `crates/mu-client`: the transport trait, the error type, the identity of a send, the send order, the time limit and the retry. The one file `lib.rs` becomes modules.
- `crates/mu-tui`: `run.rs` loses the time limit and the refusal codes. The model loses the rules of the queue of the sends and of the configuration retry, and holds the types of `mu-client`. `config.rs` keeps the fetch for the crate alone.
- `crates/mu-cli`: `client.rs` and `reached.rs` take the time limit and the fetch from `mu-client`. The test `source_rules.rs` gets one rule.
- The Contributing page for the workspace: the part "Seams" loses three entries of its last column. They are the client rules that `mu-cli` takes from `mu-tui`, the sends of the terminal client and the store hash.
- A new decision page, "Client layers", which holds the layer table and the rules of the layers. The architecture page of the terminal client also changes.
- A change note, because the notice of a lost stream is new.
- No change to the API. `mu-client` gets three direct dependencies that are in the lock file already: `hyper-util`, `tower-service` and `tracing`.
