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
| Screen rules | A later crate | The worlds, the focus and the panes | One concrete type |
| View | `mu-tui`, and later the native app | What a person sees and types | One for each client |

The [target architecture](/architecture/target/) shows which layers are built.

### The rules of the layers

| Rule | What enforces it |
|---|---|
| A crate holds one or more whole layers, and each edge between two crates is in `ALLOWED_EDGES` | The test `real_workspace_has_no_violation` in `crates/mu-cli/tests/workspace_boundary.rs` |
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

## Alternatives

| Alternative | Why not |
|---|---|
| A tool that reads the source and checks the layers, in the style of ArchUnit | It adds a tool for a rule that the crate graph already holds |
| The seam at the level of an HTTP request, the trait `ClientTransport` of `connectrpc` | Each transport then carries HTTP/2 and names `connectrpc`. The client then also needs a type parameter, which each caller repeats |
| An enum of the transports in `mu-client` | The crate then names the TLS library, the tailnet library and iroh, and each client carries them all |
| A trait over the client | Only one client implementation ships. A model that takes messages and returns effects needs no client in its tests |

A stream of bytes is the smallest contract that a Unix socket, a TLS connection, a tailnet connection and an iroh stream share.
