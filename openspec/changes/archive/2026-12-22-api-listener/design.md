# Design

## Context

See proposal.md, Why. `serve` in `crates/mu-server/src/serve.rs` takes a path. It takes the lock, removes a stale socket file, binds the socket, sets the mode 0600, writes one line to stderr and runs `axum::serve`. Each handler of `PortalApi` in `crates/mu-server/src/service.rs` gets a `RequestContext` and ignores it. `portal.proto` holds one service with 32 calls. The issue says 31, because `MigrateConfig` came later.

The facts about the libraries come from their sources at the versions in `Cargo.lock`, and from two throwaway programs outside the repository:

- `Interceptor::intercept_head` of `connectrpc` runs for each protocol and each kind of stream before the server reads the body. A refusal there ends the call, and no handler runs.
- `axum::serve` takes any type that implements `axum::serve::Listener`. Its make-service with `ConnectInfo<Caller>` calls the trait `Connected` for each connection and puts the result into the extensions of each request. `axum` implements `Listener` for the `UnixListener` of `tokio`.
- `cedar-policy` 4.16.0, with no default feature, accepted the policy of D4 in its strict validation and refused a policy with a wrong service name. The 18 pairs of scope and service gave the answers of the spec. One decision took about 2 µs.

## Goals / Non-Goals

**Goals:**

- One place that decides if a caller may make a call.
- One path that serves a listener, whatever its kind.
- The same behavior as today for each client on the Unix socket.

**Non-Goals:**

- A second listener, or a type for a device. #653 adds both.
- A policy that a player can edit.

## Decisions

### D1: Six services in one schema file

`crates/mu-proto/proto/mu/v1/portal.proto` holds the six services of the spec `api-access`. Each call keeps its name, its messages and its comment. The service `PortalService` goes away, with no alias.

`PortalApi` stays one type and implements the six generated traits. The handlers move between `impl` blocks. Four of them change in one way: `SaveLayout`, `EditLayout`, `UseLayout` and `AddWorld` record the world of the request before a check can refuse it. `PortalApi::router` registers the six services on one `Router`.

Alternative: keep one service and give each call a scope in a table. The owner refused it, because the split is the better structure and the API has no stable release yet. Alternative: three services, one for each scope. It keeps the calls about worlds, secrets and the process in one group.

### D2: The listener is a value

A new module `crates/mu-server/src/listener.rs` holds two parts.

`UnixSocket::bind(path)` does the steps of today in their order: the lock, the removal of a stale file, the bind and the mode 0600. The value holds the `UnixListener`, the path and the lock. At the end, the server removes the socket file and then releases the lock, because `mu server stop` waits for both in this order. A drop of the value does the same, so an error between the bind and the first request leaves no file.

`serve_on(listener, router, stopped)` is private to `mu-server` and generic over `axum::serve::Listener`. It runs `axum::serve` with the caller of each connection (D3) and ends when `stopped` resolves. It is the only place that calls `axum::serve`.

`Host::serve` takes a `UnixSocket` in place of a path. `mu-cli` binds the socket right before the call. The check of a journal that waits for a restore then runs after the bind. If it fails, the drop removes the file. The line on stderr still comes after the check, with the same text.

The steps of a stop move out of the closure of the graceful shutdown into one future that runs once. It stops the worlds, ends the streams and then resolves a `watch` channel. Each `serve_on` waits for that channel. So a second listener stops with the first one.

The rule about traits holds: the project writes no trait. The trait `Listener` belongs to `axum`, and this change adds no implementation of it to the product. A TLS listener of #653 implements it, and the crate `tls-listener` shows that its handshakes can run in parallel behind this trait.

Alternative: a concrete type for each listener that owns its accept loop. It repeats the stop and the caller for each one. It allows a setting for HTTP/2 keep-alive, which `axum::serve` does not have. #43 can get the same with another loop inside `serve_on`, and the listeners stay.

### D3: The caller comes from the connection

A new module `crates/mu-server/src/access.rs` holds `Scope` (`Read`, `Play`, `Owner`) and `Caller`. `Caller` has private fields: the kind of the listener, today only `Unix`, and the scope. `Caller` implements `Connected` of `axum` for each listener type. For the `UnixListener` it gives `Unix` and `Owner`. So the type of the listener decides the caller, and no setting and no header can change it.

Only a test can make a caller with a lower scope: a listener type under `#[cfg(test)]` holds a scope and gives it to its connections.

### D4: Cedar decides

The files `crates/mu-server/src/access/policy.cedar` and `crates/mu-server/src/access/schema.cedarschema` hold the rules. `include_str!` puts the policy into the binary, and the server parses it once at the start.

| Part of a request to Cedar | Value |
|---|---|
| principal | `Caller`, with the attribute `listener` and one parent, its `Scope` |
| action | the full name of the service, such as `Action::"mu.v1.PlayService"` |
| resource | `Server::"mu"` |

`Scope::"owner"` is in `Scope::"play"`, and `Scope::"play"` is in `Scope::"read"`. The policy has one `permit` for each scope:

```cedar
permit(principal in Scope::"read", action == Action::"mu.v1.ViewService", resource);
permit(principal in Scope::"play", action in [Action::"mu.v1.PlayService", Action::"mu.v1.LayoutService"], resource);
permit(principal in Scope::"owner", action in [Action::"mu.v1.WorldService", Action::"mu.v1.SecretService", Action::"mu.v1.ServerService"], resource);
```

Cedar refuses what no `permit` allows, so a new service with no rule is closed. The policy has no `forbid`, because Cedar skips a policy whose evaluation fails, and a skipped `forbid` would open a call. The schema serves the test that validates the policy. The binary does not read it.

The attribute `listener` lets #653 write a rule that only the Unix socket passes, for the calls that pair or remove a device.

Alternative: one compare of two ordered values in Rust. It is smaller by 31 crates and about 5 MB, and today it gives the same answers. The owner chose Cedar, so that rules about a device or a world can follow in the same language. A rule about a world needs a value of the request, which `intercept_head` does not have. Such a rule needs a second check in the handler or after the decode.

### D5: One check before each handler

`Access` in `crates/mu-server/src/access.rs` implements `connectrpc::Interceptor` with `intercept_head`. `PortalApi::router` mounts the `ConnectRpcService` with this interceptor, so no router without the check exists. For each request it does these steps:

1. A path with no registered method gets `unimplemented`, as today.
2. A request with no caller in its extensions gets `unauthenticated` and the message `the server does not know the caller of this call`.
3. Cedar decides for the scope of the caller and the service of the call. On `Allow`, the call goes on.
4. Else the call gets `permission_denied`. To name the needed scope, the check asks Cedar for each scope from `read` to `owner` and takes the first one that Cedar allows. So the policy is the only source of the scopes. If Cedar allows none, the message is `no scope allows this call`.

### D6: The client counts permission_denied as a refusal

`Refusal` in `crates/mu-client/src/error.rs` gets `PermissionDenied`, and `Code` loses it. Then `ClientError::reason` gives the sentence alone, and `on_control_error` in `crates/mu-model/src/server.rs` shows a warning, as for each other refusal. A send that the server refuses goes back to the editor, as today.

The layout writes do not use `reason`. Their function `text_of` in `crates/mu-model/src/calls.rs` prints the code in front of the message. It takes `ClientError::reason` for a refusal. So each refused layout write shows the message alone, also for the older codes such as `failed_precondition`. The spec `client-connection` asks for this already. The text of a failed call and of a call with no answer stays.

A save of a layout that meets a conflict keeps its own error, `SaveError::Conflict`. It holds the version of a file that exists, or none if the file is gone, so the client can compare. The old text of the requirement did not name this error, and the new text does.

`PortalClient` holds one generated client for each service over the same shared connection. Its public methods do not change. The stream of the events uses the client of `ViewService`.

### D7: A stream keeps the scope of its start

The check runs when a call starts. The caller of a connection never changes. So an open stream keeps its scope until it ends.

If #653 removes a device or changes its scope, its listener closes the connections of that device. Each open stream then ends, and the client reports a lost stream. The next connection gets the new scope, or the handshake fails. The place for this is the type of the connection that the listener gives to `axum`, because `serve_on` never sees one connection.

### D8: Telemetry

`call_span` in `crates/mu-server/src/service.rs` takes the `Spec` of the call, with the service and the method, and the `Caller` or none. A handler reads both from its `RequestContext`, and the check reads both from the `RequestHead`. The span gets two more fields, `mu.listener` and `mu.scope`. The `call_span` of `crates/mu-client/src/telemetry.rs` takes the generated `Spec` of the call, so the two sides use the same names.

No handler runs for a refused call. So the check makes the span itself, with the same function, and marks it as failed. This span has no `mu.world`, because the world is in the body, and the server did not read it. A request with no caller gets a span with `unauthenticated`, with no `mu.listener` and no `mu.scope`, and it writes no warning. Only a listener with an error in its code can cause it. A refusal by scope also writes one `tracing` warning with the service, the method, the listener and the scope. Names from the schema and three fixed words fill it, so no value of the request can enter it.

The requirement "A span for each API call" promised a span and an error for every call. The server never did that for a call that `connectrpc` ends outside the handler, or for a stream that fails later. The requirement now states what the server does, and issue 758 holds the stronger promise.

The check is on the path of each call, but a call is no hot path in the sense of the page about telemetry. It gets no metric. The count of the spans with `permission_denied` gives the number of the refusals.

### D9: What #653 gets

| #653 needs | This change gives |
|---|---|
| A second listener | `serve_on`, and one stop for all listeners (D2) |
| A caller for a device | `Connected` for its listener type, and a new kind of listener in `Caller` (D3) |
| A call that only the host can make | The attribute `listener` for a Cedar rule (D4) |
| The end of the connections of a removed device | D7 |

Before a network listener ships, #653 must limit the warnings of refused calls, because a remote caller can cause them. It must also add the scope to the glossary and bring the scope table of the pairing page in line with the spec `api-access`.

### D10: Documentation

- A new page `docs/src/content/docs/decisions/api-access.md` states the decision: the caller, the scopes, the six services, Cedar, and the alternatives.
- `docs/src/content/docs/decisions/telemetry.md`: the two rows of the API spans, the two new attributes and the span of a refused call.
- `docs/src/content/docs/decisions/configuration-ownership.md`: the part "A write of a world" says that a remote transport needs a check of the caller. The check exists then, so the text names it.
- `architecture/target.c4`: the parts "Listeners" and "Caller and scope" and the relations from the Unix socket to the API become built. The other listeners stay planned. `docs/src/content/docs/architecture/target.mdx` and the overview picture `target-state` show the same state.

### Enforcement

| Rule | What enforces it |
|---|---|
| Each call has the scope of the spec | The test `each_call_has_the_scope_of_the_spec`, which holds the table and compares it with `Router::methods` |
| The policy names only services that exist | The test `the_policy_fits_the_schema`, and the table test |
| No handler runs before the check | `PortalApi::router` is the only router, and the tests of the refusals call through it |
| The dependency list | `crates/mu-cli/tests/workspace_boundary.rs` and `cargo deny` |
| The version of `cedar-policy` | Renovate, from `[workspace.dependencies]` |

No new trait of the project, so the change adds no contract test. The change does not touch stored data: neither a scope nor a caller goes into the journal, the configuration or the secrets. So it needs no migration.

## Risks / Trade-offs

- [A new `mu` cannot stop a server of the old build] → The change note names the step before the upgrade. The owner accepted this.
- [`axum::serve` has no setting for HTTP/2 keep-alive, so a client that vanished holds its stream] → Only `serve_on` calls it. #43 can put another accept loop there, and the listeners stay.
- [Cedar brings many crates into the server] → `cargo deny` checks their licenses and advisories. It has build scripts, and more crates run only at build time. Default features are off.
- [A later call lands in the wrong service] → The table test fails until the author adds the call to the table, and a review reads that line.
- [The split touches each test that names a service] → The compiler finds each generated client. A search for `PortalService` finds each span name.

## Migration Plan

1. The change note says: run `mu server stop` with the old `mu`, install the new one, then start the server.
2. To go back, stop the server with the new `mu` and start the old one. No stored data changes, so both builds read the same files.

## Requirement map

| Requirement | Decision |
|---|---|
| Each request has a caller with a scope | D3, D4, D5 |
| The Unix socket gives the scope owner | D2, D3 |
| The calls that need the scope read | D1, D4 |
| The calls that need the scope play | D1, D4 |
| The calls that need the scope owner | D1, D4 |
| A call with no rule is refused | D4, D5 |
| A request with no caller is refused | D5 |
| A refusal names both scopes | D5 |
| A refused call has no effect | D5 |
| A stream keeps the scope of its start | D7 |
| An API span names its listener and its scope | D8 |
| A call that the server refuses for its scope leaves a span and a warning | D8 |
| A span for each API call | D1, D8 |
| A span for each command of a world | D1, D8 |
| The span of a search carries its counts | D1, D8 |
| An error names its kind | D6 |
| The client library makes a span for each call | D1, D8 |

## Reuse

- `crates/mu-server/src/listener.rs` (new) takes the functions `lock`, `lock_path` and `clear` of `crates/mu-server/src/serve.rs`, and the trait `Listener` of `axum`.
- `crates/mu-server/src/access.rs` (new) uses `Interceptor` of `connectrpc` and `ConnectInfo` of `axum`.
- `crates/mu-server/src/access/policy.cedar` (new) and `crates/mu-server/src/access/schema.cedarschema` (new) use the crate `cedar-policy`.
- `crates/mu-server/src/access/tests.rs` (new) uses the served API of `crates/mu-server/src/test_api.rs` (new).
- `crates/mu-server/src/test_api.rs` (new) is the helper of `crates/mu-server/src/images/tests/call.rs`, moved out so that two test modules share it. The capture `Logs` of `crates/mu-server/src/images/tests.rs` moves there too, and it reads the warnings and the spans.
- The refusal of `permission_denied` follows the other refusals in `crates/mu-client/src/error.rs`.
- `docs/src/content/docs/decisions/api-access.md` (new) follows the form of `docs/src/content/docs/decisions/pairing.md`.

## Invariants

- I1: No handler runs for a request that the check refused. Enforced: `crates/mu-server/src/service.rs`. Test: `a_refused_stop_changes_nothing` and `a_refusal_does_not_wait_for_the_body` in `crates/mu-server/src/access/tests.rs`.
- I2: Each call that the server serves is in one table of the spec, and needs the scope of that table. Enforced: `crates/mu-server/src/access/policy.cedar`. Test: `each_call_has_the_scope_of_the_spec` in `crates/mu-server/src/access/tests.rs`.
- I3: A request with no caller is refused. Enforced: `crates/mu-server/src/access.rs`. Test: `a_request_with_no_caller_is_refused` in `crates/mu-server/src/access/tests.rs`.
- I4: The caller comes from the type of the listener alone. Enforced: `crates/mu-server/src/access.rs`. Test: `a_header_does_not_raise_the_scope` in `crates/mu-server/src/access/tests.rs`.
- I5: After a stop, the socket file is gone before the lock is free. Enforced: `crates/mu-server/src/listener.rs`. Test: none: the order of two steps in one function, which a review reads. The tests of `mu server stop` in `crates/mu-cli/tests/server_control.rs` cover that both happen.
- I7: A `UnixSocket` that the server drops before it serves leaves no socket file. Enforced: `crates/mu-server/src/listener.rs`. Test: `a_wait_on_a_memory_journal_fails` in `crates/mu-server/tests/host.rs`.
- I6: The warning of a refusal holds no value of the request. Enforced: `crates/mu-server/src/access.rs`. Test: `the_warning_of_a_refusal_holds_no_text` in `crates/mu-server/src/access/tests.rs`.

## Not covered

- A client and a server from different sides of this change. The owner chose a change note alone.
- A client that still sends a body after a refusal. It can see a transport error in place of the refusal, because the server does not read the body. `connectrpc` documents this. Such a client has a scope that is too low, and no product client has one before #653.
- A request with a content type that the API does not speak. `connectrpc` refuses it before the check, so it leaves no span and no warning. No handler runs.
- An allowed call whose body is over the limit of `connectrpc` or does not decode. `connectrpc` refuses it after the check and before the handler, so it leaves no span. The client gets the error. The server had this gap before this change, and issue 758 moves the span into the interceptor.
- A call that ends at the deadline of its client. `connectrpc` drops the handler, so the span has no error. `mu-client` sends no deadline. Issue 758 holds it.
- A `BackupJournal` that fails after the start of its stream. The span ended with the start, so it has no error. The client gets the error. Issue 758 holds it.
- A `RenameWorld` whose old name is no world id. The span has no `mu.world`, because the handler records the old name only.
- A `SearchLines` that fails. It has no answer to count, so its span has no counts.
- A request with an HTTP method other than `GET` or `POST`. `connectrpc` refuses it before the check, so it leaves no span.
- A call that the program drops before its answer. The span of the client has no status.
- A stream that fails after its first message, on the side of the client. The span of the client ends at the first message, as the page about telemetry says.
- A flood of refused calls. No network listener ships in this change (D9).
- A client that asks for its own scope. It learns the scope from a refusal.
