---
verdict: approve
phase: plan
reviewed_at: 2026-12-22T19:15:42+00:00
head: e0b4c5696a7cad98f669e33013cc0ebed83b8c10
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fc31d0c3ea283b3e56852b5c813ccf3399047c42 | 65c84ad89dd1756ecf7a239130c1eb2c9786764de2ffd3660fd07b4bff207f0b | 530b31c8af94 | approve-with-notes | 7 | 0 | 0 | 0 |  |
| 2 | plan | check | e0b4c5696a7cad98f669e33013cc0ebed83b8c10 | 673aca53d9841283c8c146380a8c0d7e4d10bfdded63ad73e02b148cf3debbf3 | 3179af307624 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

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
| openspec/changes/api-listener/design.md | 5fe9fbba581c84d1fdca6a0d2c918488892feebd |  |
| openspec/changes/api-listener/explore.md | b6f6000078aea0e011d1f820a9d693a6cf28b16e |  |
| openspec/changes/api-listener/proposal.md | 3cc219736807d427ea58ead0854df5a18fe158f9 |  |
| openspec/changes/api-listener/specs/api-access/spec.md | e6d44f6ef6770f33ba0dbd352b7a250dacec7145 |  |
| openspec/changes/api-listener/specs/client-connection/spec.md | a2822dca83b92f46f3598ca8e4a472df27864f73 |  |
| openspec/changes/api-listener/specs/telemetry/spec.md | bd9cd761bb3609e597def6670b5f825b27ad226c |  |
| openspec/changes/api-listener/tasks.md | sha256:cdf2a234467f3fe5add838314205b13f9cf06e48eb977a4be360fdd31fea829b |  |
