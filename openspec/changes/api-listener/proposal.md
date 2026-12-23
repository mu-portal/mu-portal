# Proposal

## Why

GitHub issue #296 tracks this change. The server binds one Unix socket itself, and no handler knows who calls it. A client on another device needs a second listener, and the server must then allow or refuse each call by its caller. This change builds that seam, so that the pairing change (#653) adds only the network and the keys.

## What Changes

- `Host::serve` takes a listener as a value. The Unix socket is the only listener that ships. A private function serves any type that implements the trait `Listener` of `axum`, so a second listener uses the same path.
- Each request carries a caller. The caller holds the listener that it came through and a scope: `read`, `play` or `owner`. The Unix socket gives `owner`.
- A check runs before each handler, and before the server reads the body of the request. It refuses a call whose scope is too low. The policy engine Cedar decides, with a policy file inside the binary.
- **BREAKING**: `PortalService` splits into six services: `ViewService`, `PlayService`, `LayoutService`, `WorldService`, `SecretService` and `ServerService`. Each service needs one scope. No message changes. The path of each call changes, so a client and a server from different sides of this change cannot talk to each other.
- A refused call gives the code `permission_denied` and a sentence that names both scopes. The client library counts this code as a refusal, so a person reads only the sentence.
- Each API span names its listener and its scope. A refused call leaves a span and one warning in the log.

## Capabilities

### New Capabilities

- `api-access`: who a caller of the API is, which scope each call needs, and what a caller with a scope that is too low gets.

### Modified Capabilities

- `client-connection`: `permission_denied` is a refusal, and the spans of the client carry the names of the new services.
- `telemetry`: the API spans carry the names of the new services, the listener and the scope. A refused call leaves a span and a warning. The requirement of the API spans states which calls get a span and an error, because the old text promised more than the server does.

## Impact

- `crates/mu-proto`: the file `portal.proto` holds six services in place of one.
- `crates/mu-server`: two new modules, `access` for the caller, the scope and the check, and `listener` for the Unix socket. `serve.rs`, `host.rs` and `service.rs` change.
- `crates/mu-client`: one generated client for each service, over the same connection. `error.rs` gets one more refusal.
- `crates/mu-cli`: the start of the server binds the socket and gives it to the host. No verb changes.
- Dependencies: `cedar-policy` for `mu-server`. In a throwaway program it added about 5 MB and 31 crates that `mu` does not have, and 14 more that only the build uses. Its license is Apache-2.0.
- Documentation: a new decision page about the access to the API, the pages about telemetry, the ownership of the configuration and the target architecture, the LikeC4 model and the overview picture.

## Choices the owner will notice

- **The upgrade needs a stop with the old `mu`.** A new `mu` cannot stop, restart or attach to a server of the old build. It prints `unimplemented` and the missing path. The change note says to run `mu server stop` with the old `mu` first. No code detects the case. The owner chose this.
- The pull request of the implementation has the type `feat!`, and its change note starts with `Breaking:`.
- The names of the API spans change, such as `mu.v1.PlayService/Send`. A saved query or a dashboard that names `mu.v1.PortalService` finds nothing after the upgrade.
- `play` covers `ReloadConfig` and the three layout writes. A reload writes nothing, but it can change or drop a live world.
- `read` sees the whole history, with the texts that the player typed and did not send.
- `read` also sees the path of the configuration directory and of the journal, because `ListWorlds` and `GetServerStatus` report them.
- A refusal reads `this needs the scope play, and this client has the scope read`. In the terminal client, it is a warning.
- Each refused write of a layout loses the code in front of its message, such as `failed_precondition: `. The other refusals show the message alone already.
- The log gets one warning for each refused call, with no limit. No caller can cause one yet, because the Unix socket gives `owner`.
- Nobody can edit the policy. It is part of the binary.
- Untested in the product: a caller with the scope `read` or `play`. Tests inside `mu-server` give a test listener these scopes.

## Not in this change

- A device key, `mu pair`, TLS and a TCP listener. #653 holds them.
- iroh and a tailnet node.
- A rule that depends on a world, a device or a request value.
- A way for a client to ask for its own scope.
- A limit for the warnings of refused calls. #653 must add one before a network listener ships.
- The close of the connections of a removed device. #653 builds it.
- HTTP/2 keep-alive, which finds a client that vanished (#43).
- The trace context of a client (#579) and the direct writes of configuration (#173).
- SEC-2 of #264 gets its check here for `StopServer` and `RestartServer`. The rest of #264 stays open.
- The pairing page. It says that `play` can send, connect and use layouts, and it does not name a reload. #653 brings that table in line.
- The glossary. No player can meet a scope before #653, so #653 adds the word.

## Where this differs from the convention of the field

- An API of this size often has one service, with a table or an annotation that gives a scope to each method. Here the service carries the scope, so a new call gets its scope from its place. A change of the scope of one call then moves the call to another service.
- A service with Cedar often loads its policies from a store or a file that an administrator edits. Here the policy is part of the binary.
- A server with a check for each request often accepts a token in a header. Here the caller comes from the connection alone, and no header can change it.
