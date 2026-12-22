---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-22T19:11:30+00:00
head: fc31d0c3ea283b3e56852b5c813ccf3399047c42
round: 1
next_id: 8
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| `serve` takes a listener | goal | Each request has a caller with a scope; The Unix socket gives the scope owner |
| a layer gives each request a caller and a scope | goal | Each request has a caller with a scope; The Unix socket gives the scope owner; A request with no caller is refused; A stream keeps the scope of its start |
| each API call names the scope that it needs | goal | The calls that need the scope read; The calls that need the scope play; The calls that need the scope owner; A call with no rule is refused |
| `Host::serve` takes a listener as a value. The Unix socket is the only listener that ships. A private function serves any type that implements the trait `Listener` of `axum`, so a second listener uses the same path. | what-changes | Each request has a caller with a scope; The Unix socket gives the scope owner |
| Each request carries a caller. The caller holds the listener that it came through and a scope: `read`, `play` or `owner`. The Unix socket gives `owner`. | what-changes | Each request has a caller with a scope; The Unix socket gives the scope owner; A request with no caller is refused; A stream keeps the scope of its start |
| A check runs before each handler, and before the server reads the body of the request. It refuses a call whose scope is too low. The policy engine Cedar decides, with a policy file inside the binary. | what-changes | A refused call has no effect; A call with no rule is refused; A request with no caller is refused; The calls that need the scope read; The calls that need the scope play; The calls that need the scope owner |
| **BREAKING**: `PortalService` splits into six services: `ViewService`, `PlayService`, `LayoutService`, `WorldService`, `SecretService` and `ServerService`. Each service needs one scope. No message changes. The path of each call changes, so a client and a server from different sides of this change cannot talk to each other. | what-changes | The calls that need the scope read; The calls that need the scope play; The calls that need the scope owner; A call with no rule is refused; A span for each API call; A span for each command of a world; The span of a search carries its counts; The client library makes a span for each call |
| A refused call gives the code `permission_denied` and a sentence that names both scopes. The client library counts this code as a refusal, so a person reads only the sentence. | what-changes | A refusal names both scopes; An error names its kind |
| Each API span names its listener and its scope. A refused call leaves a span and one warning in the log. | what-changes | An API span names its listener and its scope; A call that the server refuses for its scope leaves a span and a warning |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach,plan-edges | should-fix | in-change | pap-1: D6 says that a refusal shows the sentence alone, but the layout writes do not use `ClientError::reason`. A refused SaveLayout or UseLayout, both at the scope play, shows `permission_denied: ` in front of the sentence.; ped-2: A refusal by scope of SaveLayout, EditLayout or UseLayout still shows the code in front of the sentence in the terminal client, because the layout writes use text_of and not ClientError::reason. No task changes or tests it. | clarify.md > Q4: What does a caller with a scope that is too low get? — "The terminal client shows a warning with the sentence alone." | pap-1: Name `text_of` of `crates/mu-model/src/calls.rs` in D6 and let it use `error.reason()` for a refusal. Add to task 1.2 a test that a refused layout write gives the message with no code.; ped-2: In task 1.2, give text_of of crates/mu-model/src/calls.rs the reason of the error for a refusal. Add a unit test there: a LayoutError made from permission_denied with the sentence of the spec holds no permission_denied. Run cargo nextest run -p mu-model --locked. |  |  | wrong-behaviour |
| R-2 | plan-edges | should-fix | in-change | The modified telemetry requirement puts mu.world on the span of each call that names a world, but the check makes the span of a refused call before the body is read, so a refused Send can never carry it. | specs/telemetry/spec.md > Requirement: A span for each API call — "A call that names a world SHALL carry `mu.world` with the world id." | Limit the sentence of the requirement to a call that the check lets through, and state in D8 that the span of a refused call has no mu.world. In task 4.2, let the Send at read of the_warning_of_a_refusal_holds_no_text also assert that its span carries no mu.world. |  |  | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | D2 moves the bind before the check of a journal that waits for a restore, so a failed check now depends on the drop of UnixSocket to remove the file. No task tests that the file is gone, and the test of that failure reads only the error text. | design.md > D2: The listener is a value — "The check of a journal that waits for a restore then runs after the bind. If it fails, the drop removes the file." | In task 2.1, extend a_wait_on_a_memory_journal_fails in crates/mu-server/tests/host.rs: after the error, s.sock does not exist and mu_server::serve::lock, or its new path, takes the lock again. Make sure that it fails with the removal taken out of the drop. |  |  | false-test |
| R-4 | plan-fit | should-fix | in-change | The tests of access must read spans and log lines, but the plan moves only the served API to test_api.rs. It does not name the Logs capture of images/tests.rs, which is private there, so access/tests.rs would get another copy. | tasks.md > 4. Telemetry — "Add three tests to `crates/mu-server/src/access/tests.rs` that read the spans and the log of a served API." | In the Reuse row of test_api.rs and in task 2.2 or 4.2, move `Logs` with its `dispatch`, `text` and `with` from images/tests.rs to test_api.rs. Use it in both test modules to read the spans and the warning. |  |  | drift |
| R-5 | plan-approach | suggestion | in-change | D8 lets the check make its span with the same `call_span`, which takes a `RequestContext`. `intercept_head` gets a `RequestHead` and no `RequestContext`, so the check cannot call the function as D8 states it. | design.md > D8: Telemetry — "takes the `RequestContext` in place of the name of the method" | Let `call_span` of the server take the `Spec` and the `Caller`. A handler reads both from its `RequestContext`, and the check reads both from the `RequestHead`. Task 1.1 already says `Spec`. |  | severity? blocker 0.72 |  |
| R-6 | plan-approach | suggestion | in-change | D2 rejects an own accept loop because it gives nothing back. It does give something: the loop can set the HTTP/2 keep-alive, which `axum::serve` cannot, as the risk list of the same design says. | design.md > D2: The listener is a value — "It repeats the stop and the caller for each one, and it gives nothing back." | Say in D2 that an own loop gives the keep-alive setting, and that #43 can add it inside `serve_on` with no change to the listeners. |  |  |  |
| R-7 | plan-edges | suggestion | in-change | A request with no caller has no listener and no scope, but the telemetry spec puts both on the span of each API call. The plan does not say what the span of this refusal holds, or if one exists. | specs/telemetry/spec.md > Requirement: An API span names its listener and its scope — "The span of each API call SHALL carry `mu.listener`, the listener that the call came through, and `mu.scope`, the scope " | Say in D8 that a request with no caller leaves a span with no mu.listener and no mu.scope, or no span, and list the case in Not covered of design.md. |  | severity? should-fix 0.76 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fc31d0c3ea283b3e56852b5c813ccf3399047c42 | 65c84ad89dd1756ecf7a239130c1eb2c9786764de2ffd3660fd07b4bff207f0b | 530b31c8af94 | approve-with-notes | 7 | 0 | 0 | 0 |  |

## Judge

judge: 14 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The goal and the first item of What Changes ask that `serve` takes a listener. The rules of the specs keep internal names out of a requirement, so the map uses the requirements that state its observable result: a caller has the listener of its connection, and the Unix socket gives owner. D2 and task 2.1 build the form.
- plan-approach: The goal sentence `It adds no network code and no key` is a limit and not a part to build, so the intent map has no entry for it. The Non-Goals and the part `Not in this change` hold it.
- plan-approach: The `mu` verbs print the whole text of an error, with the code in front. The proposal says that a person reads only the sentence, but Q4 of clarify.md limits this to the terminal client. No verb can have a scope below owner in this change, so this is no finding.
- plan-approach: The 32 calls of portal.proto are the 32 calls of the three tables of the spec api-access, each one time.
- plan-approach: The two throwaway programs are not in the repository. The size of Cedar, the count of its crates, the 2 microseconds and the 18 answers are read from the record alone. The version, the license and the default features of cedar-policy 4.16.0 agree with its sources.
- plan-edges: I1: No handler runs for a request that the check refused \| enforced at PortalApi::router with intercept_head \| boundary test a_refused_stop_changes_nothing and a_refusal_does_not_wait_for_the_body
- plan-edges: I2: Each served call is in one table and needs the scope of that table \| enforced at access/policy.cedar \| boundary test each_call_has_the_scope_of_the_spec, which gives all 32 calls each of the three scopes
- plan-edges: I3: A request with no caller is always refused \| enforced at Access in access.rs \| boundary test a_request_with_no_caller_is_refused
- plan-edges: I4: No header or field changes the caller \| enforced at Connected for each listener type \| boundary test a_header_does_not_raise_the_scope
- plan-edges: I5: The socket file is always gone before the lock is free after a stop \| enforced at listener.rs \| boundary test none for the order, as the design says. The tests of mu server stop read that the file is gone
- plan-edges: I6: The warning of a refusal never holds a value of the request \| enforced at access.rs, from the Spec and fixed words \| boundary test the_warning_of_a_refusal_holds_no_text
- plan-edges: I7: A service with no rule is refused for every scope \| enforced at the default of Cedar \| boundary test a_service_with_no_rule_is_refused
- plan-edges: I8: The Unix socket always gives owner \| enforced at Connected for UnixListener \| boundary test stop_running_server and span_of_a_send
- plan-edges: I9: A UnixSocket that is dropped before it serves leaves no file \| enforced at the drop in listener.rs \| boundary test none (ped-3)
- plan-edges: I10: A call that names a world always carries mu.world \| enforced at named_world in the handlers, none for a refused call \| boundary test none for a refused call (ped-1)
- plan-edges: I11: permission_denied is always a refusal in the client library \| enforced at Refusal in error.rs \| boundary test each_refusal_code_is_a_refusal
- plan-edges: The source of connectrpc 0.10.0 confirms that intercept_head runs before the body for unary, streaming and GET requests, and with no Spec for an unknown path. A verb other than GET and POST gets 405 before the check, and no handler runs.
- plan-edges: The claims of the design about Cedar were not run here. No enforcement script exists yet, so no edge input was run.
- plan-fit: pfi-1: a second type of the same shape is in crates/mu-core/tests/support/mod.rs:585, which the unit tests of mu-server cannot import. A new capture in access/tests.rs would be the third of this shape in the repository.
- plan-fit: D8 says that the check marks the span of a refused call as failed. The helper for this is `failed` at crates/mu-server/src/service.rs:619; it is private to that module.
- plan-fit: The other rows of `## Reuse` fit: lock, lock_path and clear for listener.rs, the traits of axum and connectrpc for access.rs, the served API of images/tests/call.rs, the codes! enums of error.rs. No existing authorization code or library in the repository competes with cedar-policy.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["clarify.md","Q4: What does a caller with a scope that is too low get?"],"The terminal client shows a warning with the sentence alone."] | fixed | 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  |  | pap-1: D6 says that a refusal shows the sentence alone, but the layout writes do not use `ClientError::reason`. A refused SaveLayout or UseLayout, both at the scope play, shows `permission_denied: ` in front of the sentence.; ped-2: A refusal by scope of SaveLayout, EditLayout or UseLayout still shows the code in front of the sentence in the terminal client, because the layout writes use text_of and not ClientError::reason. No task changes or tests it. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: A span for each API call"],"A call that names a world SHALL carry `mu.world` with the world id."] | fixed | 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  |  | The modified telemetry requirement puts mu.world on the span of each call that names a world, but the check makes the span of a refused call before the body is read, so a refused Send can never carry it. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D2: The listener is a value"],"The check of a journal that waits for a restore then runs after the bind. If it fails, the drop removes the file."] | fixed | 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  |  | D2 moves the bind before the check of a journal that waits for a restore, so a failed check now depends on the drop of UnixSocket to remove the file. No task tests that the file is gone, and the test of that failure reads only the error text. |
| R-4 | 1 | 1 | should-fix | in-change | drift | ["artifact",["tasks.md","4. Telemetry"],"Add three tests to `crates/mu-server/src/access/tests.rs` that read the spans and the log of a served API."] | fixed | 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  |  | The tests of access must read spans and log lines, but the plan moves only the served API to test_api.rs. It does not name the Logs capture of images/tests.rs, which is private there, so access/tests.rs would get another copy. |
| R-5 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D8: Telemetry"],"takes the `RequestContext` in place of the name of the method"] | fixed | 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  | severity? blocker 0.72 | D8 lets the check make its span with the same `call_span`, which takes a `RequestContext`. `intercept_head` gets a `RequestHead` and no `RequestContext`, so the check cannot call the function as D8 states it. |
| R-6 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: The listener is a value"],"It repeats the stop and the caller for each one, and it gives nothing back."] | fixed | 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  |  | D2 rejects an own accept loop because it gives nothing back. It does give something: the loop can set the HTTP/2 keep-alive, which `axum::serve` cannot, as the risk list of the same design says. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/telemetry/spec.md","Requirement: An API span names its listener and its scope"],"The span of each API call SHALL carry `mu.listener`, the listener that the call came through, and `mu.scope`, the scope of its caller."] | fixed | 0e06f7dd1ba791572125b6bda331bfc28fb63dcb | 1 |  | severity? should-fix 0.76 | A request with no caller has no listener and no scope, but the telemetry spec puts both on the span of each API call. The plan does not say what the span of this refusal holds, or if one exists. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/api-listener/.openspec.yaml | 0a6e775016a8b24c0a5f1aaeae80ad00c9768bbd |  |
| openspec/changes/api-listener/clarify.md | 238ccff3ae9a77a434a3695bbf6f48538e61ad22 |  |
| openspec/changes/api-listener/design.md | ea6d683036162ec7a8d819f2ca37cc8cafc6747c |  |
| openspec/changes/api-listener/explore.md | b6f6000078aea0e011d1f820a9d693a6cf28b16e |  |
| openspec/changes/api-listener/proposal.md | 9599bf6d3891c9b60bb171f6a371b74b6861b9bb |  |
| openspec/changes/api-listener/specs/api-access/spec.md | e6d44f6ef6770f33ba0dbd352b7a250dacec7145 |  |
| openspec/changes/api-listener/specs/client-connection/spec.md | a2822dca83b92f46f3598ca8e4a472df27864f73 |  |
| openspec/changes/api-listener/specs/telemetry/spec.md | 53bf868681731c69e245a4e7e53d52a3ac35c49d |  |
| openspec/changes/api-listener/tasks.md | sha256:24c9b3aa8091eecf3ef570450c73294cb15575960cd8a1092edf81ecec3ac5b6 |  |
