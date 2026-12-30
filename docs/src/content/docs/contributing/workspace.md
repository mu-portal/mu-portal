---
title: Workspace layout
description: The crates, their allowed dependencies, the test that enforces them and the rules for seams.
sidebar:
  order: 2
---

## Directories

| Path | Holds |
|---|---|
| `crates/` | The crates of the product |
| `spikes/` | Time-limited experiments, in a separate Cargo workspace |
| `docs/` | This documentation site |
| `architecture/` | The LikeC4 architecture model |
| `openspec/` | The specs and the changes |
| `.changes/` | The [change notes](/contributing/changelog/) and the text of each version |

## Crates

| Crate | Holds |
|---|---|
| `mu-proto` | API schema and generated code |
| `mu-config` | Shared configuration: the fields of a client layer, the key names, the entry names, the default keys, the stream names, the walk of game text, the finder of its URLs, the lock of a file, the writer of a report on stderr, the pattern engine and the styles of the line rules |
| `mu-convert` | The conversions between a layout file and the API message that carries it |
| `mu-core` | Server engine, with no knowledge of the wire format |
| `mu-server` | API server: the adapter between the engine and the schema |
| `mu-identity` | What the server and a device share: the keys, the TLS between them, the pairing link and the start of an iroh endpoint |
| `mu-remote` | The side of a device: the servers that it joined, and the transport that reaches them |
| `mu-client` | API client, with the resume of the event stream |
| `mu-drafts` | The file of the drafts of a device: the unsent text of each editor |
| `mu-model` | The screen rules that each client shares: the worlds, the current world, the lines, the history, the layouts and the shared commands, with no terminal |
| `mu-tui` | Terminal client |
| `mu-cli` | The `mu` binary and its verbs |
| `mu-fake-server` | Fake games for the tests and for the `--fake-world` flag |

`mu-tui` cannot depend on `mu-core` or `mu-server`. The terminal client reaches the server only through the API, and only its tests name `mu-client` and `mu-proto`. The released code of `mu-tui` reaches both through `mu-model`. `mu-core` cannot depend on `mu-proto` or on a crate of the wire format. The [crate layout](/architecture/crate-layout/) view shows every allowed dependency.

## The boundary test

The test file `crates/mu-cli/tests/workspace_boundary.rs` enforces the workspace rules. It has three allowlists. The first is the source of the dependency rule between crates. The second, `ALLOWED_DEV_EDGES`, names the edges that only a `[dev-dependencies]` table can use. The integration tests of `mu-core` use the fake games this way, although `mu-fake-server` depends on `mu-core`. The tests of `mu-server` use its certificates for a local host of pictures. The tests of `mu-tui` use `mu-client` and `mu-proto` this way, to give the events of a server to `mu-model`. The third names the third-party crates that each crate can use. The [crate layout](/architecture/crate-layout/) view is a copy.

The test fails for each of these:

- a crate that the allowlist does not name
- a dependency between two crates that the allowlist does not list
- a third-party crate that the third allowlist does not list for that crate
- a dependency on a crate in `spikes/`
- a Rust file in which `include!`, `include_str!`, `include_bytes!` or a `path` attribute names a path with a component `spikes`. The test also looks inside other macros and `cfg_attr`, and it joins the parts that `concat!` joins.
- a Rust file that the test cannot read as Rust tokens
- a symbolic link in a crate whose target is a file or a directory in `spikes/`
- a path dependency on a crate outside the workspace
- a crate with a license that is not Apache-2.0
- a crate that does not inherit the lints, the minimum Rust release or the `publish` field from the workspace
- a workspace that does not state `publish = false`
- a third-party dependency that does not come from `[workspace.dependencies]`

## The two crates of the pairing

`mu-identity` holds what both sides of a pairing need, so `mu-server` and `mu-remote` depend on it. It depends on `mu-config` alone, for the rule of a device name. `mu-remote` holds the side of the device, and `mu-server` never depends on it.

The trait `ApiTransport` of `mu-client` has two implementations that ship: the Unix socket in `mu-client`, and `RemoteTransport` in `mu-remote`. Both pass the same contract tests, in `crates/mu-client/src/transport/contract.rs`. `mu-client` links no library of a network transport, and the boundary test checks this. So a new network transport is a crate of its own, or a part of `mu-remote`.

## The crate of the drafts

`mu-drafts` owns the [file of the drafts](/contributing/stored-data/#the-file-of-the-drafts). Only `mu-model` depends on it, so each client saves its drafts through the core. It uses `mu-identity` for the private file and `mu-client` for the id of a world. It uses `mu-config` for the name of an editor and the lock of a file.

## How to change the crates

To add a crate or a dependency between crates, change these in the same change:

1. The allowlist in `crates/mu-cli/tests/workspace_boundary.rs`: `ALLOWED_EDGES`, or `ALLOWED_DEV_EDGES` for an edge that only the tests use.
2. The crate layout view in `architecture/model.c4`.

To add a third-party dependency, add it to `[workspace.dependencies]` in the root `Cargo.toml`. Then name it in the crate with `workspace = true`. Also add it to the third allowlist, `ALLOWED_CRATES`, in `crates/mu-cli/tests/workspace_boundary.rs`, for each crate that uses it.

Cargo chooses no release that is younger than the minimum age in `.cargo/config.toml`. To lock a younger release of one crate, such as an urgent security fix, run this command:

```bash
CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update -p <crate> --precise <version>
```

The variable turns the check off for the whole command, so do not use it with a plain `cargo update`. If the lock file already holds a younger release, a build needs no setting.

## How to change a request of the API

The schema is `crates/mu-proto/proto/mu/v1/portal.proto`. A new request that names a world that exists takes the id of the world in a field `world_id`, and never the name. The decision [Ids and names](/decisions/ids-and-names/#the-id-in-a-request) gives the rule.

To add a rule to a field of a request:

1. Write the rule as an option of the field in the schema, such as `(buf.validate.field).required = true`. The file `crates/mu-proto/proto/buf/validate/validate.proto` is a copy of the rules file of protovalidate, and it lists each rule.
2. Build `mu-proto`. Its build script makes the validators, and it fails for a rule that the generator cannot build.
3. Make sure that the handler of the request calls `checked` before it reads a field.
4. Add a test of the rule to `crates/mu-proto/src/lib.rs`.

If you remove a field, reserve its number and its name in the message. The decision [ConnectRPC API](/decisions/connectrpc-api/#the-rules-of-a-request) gives the reason.

## Seams

A seam is a place where one part of the code can change and the other part stays the same. A trait is a seam, and so is an API call. A contract test checks the behavior that every implementation of a trait must have.

New code follows these rules.

| Rule | What enforces it | Where the code does not follow it yet |
|---|---|---|
| A seam gets a trait only if two or more implementations of it ship in `mu`. A fake for a test does not count. Each other layer is a concrete type. | The plan review, through the design rule for seams in `openspec/config.yaml` | The trait `PasswordStore` of `mu-server`, which has one implementation that ships. The trait `Listener` of `mu-model`, which has one implementation that ships, the one of the terminal client |
| A trait at a seam has contract tests that take any implementation of the trait. A change that adds an implementation runs them against it. | The plan review, through a design rule in `openspec/config.yaml` | None |
| `mu-cli` only composes. It reads the arguments and the files, and it connects the parts. A rule about a world, the server or a client is in the crate that owns it. | Review, and the source rule test `crates/mu-cli/tests/source_rules.rs`, which fails when the source of `mu-cli` names a part of the recipe of a world or of the engine | None |
| A write through the API takes the context of the caller from the request. The server does not put its own kind or OS in its place. | Review, and the spec scenarios of the call | The layout writes, and the compare of the revision |
| An identity is a type. A string or a position in a list does not identify an entry, a send or a revision. | Review | The entry names and the revision |

The change that makes the code follow a rule removes that entry from the last column. If a test can enforce a rule, the change that makes the rule true adds that test.
