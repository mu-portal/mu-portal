---
name: api-listener
mode: short
status: adopted
recall: done
---
# Exploration: api-listener

## Problem

Question: How does the server learn who calls the API and what that caller may do, so that a later change can add a listener for another device?

Why: The server binds one Unix socket itself, and no handler knows the caller. A client on another device needs a second listener, and each call must then be allowed or refused by its caller (issue #296, SEC-2 of #264). The owner wants the API work first.

If nothing is done: The pairing change (#653) must change the socket code, the handlers and the network code at once, and a phone could stop the server or read each secret name.

- K1: The scopes are `read`, `play` and `owner`, and the Unix socket gives `owner` (owner, 2026-12-16, engram h5m3h25jkk).
- K2: Only the host of the server pairs or removes a device, so the layer can tell the Unix socket from each other listener (owner, 2026-12-16).
- K3: This change holds no key, no pairing, no TLS, no TCP listener, no iroh and no tailnet node (owner brief).
- K4: A trait of the project exists only at a seam with two or more implementations that ship (page contributing/workspace, engram 214xs8c1cy).
- K5: No sent line is treated as a possible password (engram zvtgrwe9b3).
- K6: The decision page about the pairing and the directory `spikes/` stay as they are (owner brief).

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A check can refuse a call before the server reads its body, for each protocol and each kind of stream. | A caller with a low scope makes the server read a body, such as a journal of a restore. | tested | `Interceptor::intercept_head` in connectrpc 0.10.0 runs before the body; a throwaway server refused `/mu.v1.PlayService/Send` with 403 `permission_denied` and no handler | none: the design states it |
| A2 | The accept loop of axum gives each request a value that its listener makes for the connection. | The caller must come from another place, such as a header, which a client can forge. | tested | The same throwaway server: a listener type with `Connected` for `Caller` put the caller `unix` into the request | none: the design states it |
| A3 | A TLS listener can stand behind the same trait of axum, with handshakes that do not wait for each other. | #653 needs another accept loop. | accepted | The crate `tls-listener` 0.11.2 has a feature `axum` and a type `SpawningHandshakes`; no TLS code ran here, and #653 tests it | none: #653 tests it |
| A4 | Cedar decides the three scopes, refuses what no policy allows, and is fast enough for each call. | The decision needs code of the project. | tested | A throwaway program with `cedar-policy` 4.16.0: 18 of 18 pairs of scope and service gave the expected answer, an action with no policy gave Deny, and one decision took about 2 µs | none: the design states it |
| A5 | A connection has one caller for its whole life. | A scope check at the start of a stream is not enough. | accepted | The owner chose C8; #653 closes the connections of a removed device | none: the spec states it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which scope do the layout writes need? | `play`, for SaveLayout, EditLayout and UseLayout. | operator | no | yes | yes |
| C2 | What does `read` see? | The whole history, typed texts included, with no filter. | operator | no | yes | yes |
| C3 | Does `PortalService` split? | Yes, now, into six services with one scope each: View (`read`), Play and Layout (`play`), World, Secret and Server (`owner`). | operator | yes | yes | yes |
| C4 | Which scope does ReloadConfig need? | `play`, so it is a call of the Play service. | operator | no | yes | yes |
| C5 | What does a person see after a refusal by scope? | A warning with the sentence alone, such as `this needs the scope play, and this client has the scope read`. The client counts `permission_denied` as a refusal. | operator | no | yes | yes |
| C6 | What decides if a caller may make a call? | Cedar, with a policy file and a schema inside the binary. No player can edit the policy yet. | operator | yes | no | yes |
| C7 | Which form does the listener have? | `axum::serve` over the trait `Listener` of axum. The project writes no trait. The owner asked why not, no reason held, and the answer said that the plan takes it unless the owner objects. | agent | yes | no | yes |
| C8 | When is the scope of a stream checked? | Once, at the start of the call. A later change that removes a device closes its connections. | operator | yes | yes | yes |
| C9 | What do the traces and the log record? | The listener and the scope on each API span, a span for a refused call, and one warning in the log for each refused call. | operator | no | yes | yes |
| C10 | What happens to a new `mu` that meets a server of the old build? | Nothing in the code. The change note says that the change is breaking and that the user stops the server with the old `mu` first. | operator | no | yes | yes |
| C11 | What does this change leave out? | Each part that K3 names, an edit of the policy by the player, a rule per world, a way for a client to read its own scope, a limit for the refusal warnings, HTTP/2 keep-alive (#43), and the trace context of a client (#579). | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The change writes no file, and neither a scope nor a caller goes into the journal or the configuration. |
| adds | yes | It adds the crate `cedar-policy` and a check in front of each handler. |
| hard | yes | The names of the services, the engine of the decision and the form of the listener are the base of #653. |
| visible | yes | The upgrade needs a stop of the server with the old `mu`, and the names of the spans change. |
| breaks | yes | Each path of the API changes. |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C3 | Six services with one scope each | none | crates/mu-proto/proto/mu/v1/portal.proto |
| C3 | One service and a table of a scope per call | none | crates/mu-proto/proto/mu/v1/portal.proto |
| C3 | Three services, one per scope | none | crates/mu-proto/proto/mu/v1/portal.proto |
| C6 | Cedar | A4 | https://crates.io/api/v1/crates/cedar-policy |
| C6 | One compare of two ordered values in Rust | none | docs/src/content/docs/decisions/pairing.md |
| C7 | The trait `Listener` of axum | A2, A3 | https://raw.githubusercontent.com/tmccombs/tls-listener/main/README.md |
| C7 | A concrete type that owns its accept loop | A1 | https://raw.githubusercontent.com/connectrpc/connect-rust/main/docs/guide.md |
| C8 | One check at the start of the call | A5 | docs/src/content/docs/decisions/pairing.md |
| C8 | A check before each message | none | docs/src/content/docs/decisions/pairing.md |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Decide from a role and an action if a request is allowed | adopt | cedar policy Rust crate schema validation authorize; the owner named Cedar | https://crates.io/api/v1/crates/cedar-policy | `cedar-policy` 4.16.0 of 2026-12-16, Apache-2.0, Rust 1.89. The throwaway program shows the behavior. It adds 31 crates and about 5 MB. |
| P2 | Refuse a call before its body | adopt | connectrpc Rust server interceptor authorization before the body | https://raw.githubusercontent.com/connectrpc/connect-rust/main/docs/guide.md | The guide names `intercept_head` for a credential check. The crate is in the workspace. |
| P3 | A TLS listener with parallel handshakes behind the trait of axum | borrow | axum Listener TLS concurrent handshake crate | https://raw.githubusercontent.com/tmccombs/tls-listener/main/README.md ; https://crates.io/api/v1/crates/tls-listener | It shows that the seam fits TLS. This change adds no TLS, so #653 decides. |

## Walkthrough

1. The user reads the change note, stops the server with the old `mu server stop`, installs the new `mu` and starts the server. Each verb and the terminal client work as before, because the Unix socket gives `owner`.
2. A user who forgets the stop reads `unimplemented` and the missing path from `mu server stop`. The change note names the way out.
3. The user looks at a trace. The span of a send has the name `mu.v1.PlayService/Send`, with `mu.listener` equal to `unix` and `mu.scope` equal to `owner`.
4. After #653, a phone with the scope `read` sends a line. The server refuses it before a handler runs, `server.log` gets one warning with the call, the listener and the scope, and the phone shows `alpha/aria: this needs the scope play, and this client has the scope read`.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A new `mu` cannot stop an old server, and the live server of the owner is one. | accepted | The owner chose a breaking change with a release note only (C10) |
| R2 | A later call gets into the wrong service and so gets the wrong scope. | designed-out | A test holds the table of the spec and compares it with the registered calls |
| R3 | `axum::serve` has no setting for HTTP/2 keep-alive, so a dead phone holds its stream. | accepted | One function calls `axum::serve`, so #43 can change the loop and keep the listeners; the owner read this limit |
| R4 | A remote caller fills the log with refused calls. | accepted | No network listener ships here; the owner read that a limit must come before one; #653 gets it as a duty |
| R5 | Cedar skips a policy whose evaluation fails. | designed-out | The default answer is Deny, no `forbid` policy exists, and a test validates the policies against the schema |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A5, C3, C6, C7; nothing is stored, so no name is renamed or moved in data | none |
| old-data | C10, R1; the journal and the configuration stay as they are | none |
| evidence | A1, A2 and A4 against the two throwaway programs; C1 to C10 against the answers of the owner; C7 is my choice after a question of the owner | none |
| cells | C2, C5, C9, C11 | none |
| undecided | ## Walkthrough steps 1 to 4 and R1 to R5 | none |
| unasked | C3 and C6 go past the seam that the issue asks for, and the owner chose both | none |
| prior-art | P1, P2, P3 and their opened sources | none |
| contradiction | C4 against the table of the pairing page, which gives `play` no reload | O1 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C4 | The pairing page says that `play` is `read` plus send, connect and use layouts, so a reload at `play` is more than the page says. | accepted | The owner chose C4 with its effect in the question. The page stays as it is by K6, and the proposal gives the correction to #653 | yes |

## Not yet specified

- The exact fields of the refusal warning: the design writes them.
- How #653 stores a device and how it closes the connections of one: #653 decides.
