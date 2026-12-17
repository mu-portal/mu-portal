---
title: Client layers
description: The layers of a client from the wire to the screen, the rules between them, and the transport trait that opens a stream of bytes.
sidebar:
  order: 33
---

## Decision

A client of `mu` is a stack of layers, from the wire to the screen. Each layer is in one crate, and a crate holds one or more whole layers.

| Layer | Crate | What it owns | Its form |
|---|---|---|---|
| Wire | `mu-proto` | The messages and the service | Generated code |
| Transport | `mu-client` | How a client reaches a server | A trait, because more than one transport will ship |
| Connection | `mu-client` | The rules of the connection | One concrete type |
| Screen rules | `mu-model` | The worlds, the focus, the lines of each pane, the history, the layouts and the shared commands | One concrete type, and one trait that the client implements |
| View | `mu-tui`, and later the native app | What a person sees and types | One for each client |

The [target architecture](/architecture/target/) shows which layers are built.

### The rules of the layers

| Rule | What enforces it |
|---|---|
| A crate holds one or more whole layers, and each edge between two crates is in `ALLOWED_EDGES` | The test `real_workspace_has_no_violation` in `crates/mu-cli/tests/workspace_boundary.rs` |
| `mu-model` links no crate of a terminal | `ALLOWED_CRATES`, and the test `mu_model_links_no_terminal` for a crate that comes through another crate |
| The released code of `mu-tui` reaches the server only through `mu-model` | `ALLOWED_EDGES`, and the test `tui_to_client_fails`. Only the tests of `mu-tui` name `mu-client` and `mu-proto` |
| The interface of `mu-model` holds only owned values, and no type of the API | The test `the_interface_of_mu_model_holds_owned_values` in `crates/mu-cli/tests/source_rules.rs` |
| `mu-client` names no crate of a network transport | `ALLOWED_CRATES` in the same file, and the test `client_to_rustls_fails`. For a crate that comes through another crate, the test `mu_client_links_no_network_transport` |
| A trait is only at a seam where more than one implementation ships | Review alone |
| A layer gives the layer above it types of its own for each error and each identity, not strings to compare | Review alone, through the rule "An identity is a type" of the [workspace page](/contributing/workspace/) |
| A layer does not call the layer above it. It gives events to a caller that asks for them | Between two crates, `ALLOWED_EDGES`. Between two layers of one crate, review alone |
| Each network transport is a crate of its own | `ALLOWED_CRATES`, because the list of `mu-client` holds no TLS, tailnet or iroh crate |

`ALLOWED_CRATES` is an allowlist. So a new crate in `mu-client` needs an edit of the test file, and a reviewer sees it.

The transport and the connection are two layers in the one crate `mu-client`, so no crate edge is between them. The rule there is that the module `transport` names no other module of the crate. Review alone holds that rule.

`ALLOWED_CRATES` reads only the crates that `mu-client` names itself. A feature of `connectrpc` can bring a TLS library with no new name in `mu-client`. So a second test reads the resolved graph of the workspace. If `mu-client` links `rustls`, `tokio-rustls`, `hyper-rustls`, `native-tls` or `iroh`, the test fails.

### The transport opens a stream of bytes

The trait `ApiTransport` of `mu-client` opens one stream of bytes to a server, or it gives an `OpenError`. An `OpenError` holds the error of the system and a text of the transport that says what failed. The stream is a boxed value with the read and write traits of Tokio. So the trait works behind `dyn`, and no caller needs a type parameter.

`mu-client` runs HTTP/2 over the stream. It gives `connectrpc` a connector that opens the transport. The connector makes an `OpenError` into the error that `connectrpc` gives for a failed connect to a Unix socket. So the text of a failed connect stays the same for each transport.

The Unix socket is the one implementation that ships, `UnixTransport`. The contract tests of the trait are behind the feature `contract` of `mu-client`. A crate of a later transport turns the feature on as a dev-dependency and runs the macro `api_transport_contract!` on its own setup.

`mu-core` has a trait of the same form for the connection to a game. `mu-client` does not use it, because a client does not carry the engine, so no edge goes from `mu-client` to `mu-core`.

### The client is one concrete type

`PortalClient::over` takes any transport, and `PortalClient::unix` is the short form for a Unix socket. The client has no type parameter and no trait over it. The connection is a layer with one implementation, so it is a concrete type.

### The screen rules have one interface

`mu-model` holds the rules that each client of the player shares. They say which world has the focus, which pane gets a line, which command a text runs, and what a notice says. It draws nothing. A client uses it through three things:

- The snapshot gives the state in one copy: the worlds, the panes, the notices and the layout. It holds no line. It has a number, and each change has the next one.
- A page gives some lines of one pane. Each line has a number that stays the same while the pane holds the line.
- The listener gets each change: the new lines of the panes, or the names of the parts that changed. If a client misses a change, it takes a new snapshot. A gap in the numbers shows a missed change, but only when the next change comes. So a listener that drops a change tells its client at once.

The focus of `mu-model` can move before a client takes the change. So a client names the world of the editor when it sends a text or walks through the history, and no text goes to another world.

The terminal client uses this interface too. It does not read the state of `mu-model` directly, so a gap in the interface shows in the client that the player uses each day. Each argument and each result is an owned value, so a generated binding for Swift can carry it.

The state is behind one lock. No call of a client waits for the server, and no lock is held while the listener runs. The function `drive` talks to the server: it performs the calls, reads the event stream and gives each change to the listener.

Each client keeps what only its own screen knows: the scroll position, the selection and the typed text.

### The cost of the copy

An owned value costs a copy. The example `copy_cost` of `mu-model` measures it on a pane with 100,000 lines, which are the lines of the recorded games again and again. This is the result of a release build on an Apple M4 Max with 64 GB of memory, with 1001 runs of each.

| What | Median |
|---|---|
| The newest page of 200 lines | 5.3 µs |
| An older page of 200 lines | 5.2 µs |
| A snapshot with 20 worlds | 2.7 µs |
| A change with one line, from the event of the server to the change for the listener | 1.4 µs |

The longest single run differs from one measurement to the next. In five measurements, each single run took less than 200 µs.

A frame at 60 Hz takes about 16,700 µs. The limit for a page of 200 lines is 1000 µs, so the copy is no reason for a second, faster interface. To measure again, run `cargo run -p mu-model --release --locked --example copy_cost`.

## Alternatives

| Alternative | Why not |
|---|---|
| A tool that reads the source and checks the layers, in the style of ArchUnit | It adds a tool for a rule that the crate graph already holds |
| The seam at the level of an HTTP request, the trait `ClientTransport` of `connectrpc` | Each transport then carries HTTP/2 and names `connectrpc`. The client then also needs a type parameter, which each caller repeats |
| An enum of the transports in `mu-client` | The crate then names the TLS library, the tailnet library and iroh, and each client carries them all |
| The screen rules in `mu-client` | Each verb of `mu` then links them, and the rules of the connection lose their own crate |
| A faster way for the terminal client to read the state of `mu-model` | The two clients then use two interfaces, and only the one of the terminal client gets daily use. The measured copy is cheap |
| A trait over the client | Only one client implementation ships. A model that takes messages and returns effects needs no client in its tests |

A stream of bytes is the smallest contract that a Unix socket, a TLS connection, a tailnet connection and an iroh stream share.
