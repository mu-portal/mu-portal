---
verdict: approve
phase: plan
reviewed_at: 2026-12-15T01:35:30+00:00
head: 476b57acd9dccc6570cd06d09318a1ff86fa5b20
round: 4
next_id: 25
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
| Spec the separation properly: traits vs concrete layers | goal | A transport opens a stream of bytes; The sends of one world go in order; The configuration fetch tries again; The client library names no network transport |
| Well defined APIs | goal | An error names its kind; A refusal shows the message of the server; A send has an identity; A call has a time limit; The event stream starts from a position; A lost stream names its cause |
| Proper isolation | goal | The client library names no network transport; The verbs take the client rules from the client library |
| A crate holds one or more whole layers. The table `ALLOWED_EDGES` holds each edge between two crates. | what-changes | The client library names no network transport |
| A trait is only at a seam where more than one implementation ships. Each other layer is a concrete type. | what-changes | A transport opens a stream of bytes |
| A layer gives the layer above it types of its own for each error and each identity. It does not give strings to compare. | what-changes | An error names its kind; A send has an identity; The event stream starts from a position |
| A layer does not call the layer above it. It gives events to a caller that asks for them. | what-changes | The event stream starts from a position; A lost stream names its cause |
| `mu-client` owns the order of the sends of one world, as a queue type with no IO. The queue releases a text only after the server answered the text before it. A world that waits does not delay another world. | what-changes | The sends of one world go in order; A refused send returns the sends behind it; A lost stream returns the sends that wait |
| A send has an identity of its own type. The reply to a send names that identity, not the text. | what-changes | A send has an identity |
| `mu-client` owns the time limit of a call. It owns the retry of the configuration fetch, as a type with no IO. | what-changes | A call has a time limit; The configuration fetch tries again |
| The error of a call holds its code as an enum. A refusal for what the user asked is one variant, and a failed call is another. | what-changes | An error names its kind; A refusal shows the message of the server |
| `events` takes the sequence number to start from. A caller that kept a number resumes after it. | what-changes | The event stream starts from a position |
| `Lost` holds its cause. | what-changes | A lost stream names its cause |
| The transport is a trait in `mu-client`. It opens a stream of bytes, and `mu-client` runs HTTP/2 over that stream. The Unix socket is its one implementation in this change. Contract tests take each implementation of the trait. | what-changes | A transport opens a stream of bytes |
| `mu-client` names no crate of a network transport. A later network transport is a crate of its own. | what-changes | The client library names no network transport |
| `mu-client` makes a span for each call and for each open of a transport. It counts the lost streams and the calls with no answer. It uses `tracing`, as `mu-core` does. The export from the process of a client and the trace context to the server stay with #579. | what-changes | The client library makes a span for each call; The client library reports the opens and the losses |
| The messages of a reply stay the types of `mu-proto`. The layer of the screen rules makes its own types for the binding, so a second set here converts each message twice. | what-changes | none |
| The client stays a concrete type with no trait over it. The model takes messages and returns effects, so its tests need no client. | what-changes | A transport opens a stream of bytes |
| The model of `mu-tui` holds the queue type and the retry type of `mu-client`. It keeps what it shows of a send that waits. It takes the order, the time limit and the refusals from `mu-client`. | what-changes | The sends to a world go in order; The configuration fetch tries again |
| `mu-cli` imports no client rule from `mu-tui`. A source rule test enforces this with a list of the parts of `mu-tui` that `mu-cli` can name. | what-changes | The verbs take the client rules from the client library |
| A new decision page, "Client layers", holds the table and the rules above. | what-changes | none |
| When the event stream ends, a notice line names the cause, one time for each loss: `the client lost the server: <cause>`. The line stays in the notices. The top row still shows `disconnected`. | what-changes | A lost stream gives a notice with its cause |
| Each other text of the terminal client and of the verbs stays the same. A late call still reads `the server gave no answer in 30 s`. | what-changes | A call has a time limit; An error names its kind |
| The time limit of a call stays 30 seconds, and `connect_wait` does not change. | what-changes | A call has a time limit |
| The waits between two tries stay the same: from 100 milliseconds, twice as long each time, to at most 5 seconds. One case changes: a failure while a wait runs no longer makes the next wait longer. | what-changes | The configuration fetch tries again |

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
| 1 | plan | pass | aba6e064b58b16ab3f96858ed4278fd203174cb5 | 98eea13d77a515678852f97f071c823511f29f3cc8eb8c9750131398e0989836 | 312d3129a942 | approve-with-notes | 11 | 0 | 0 | 0 |  |
| 2 | plan | check | 9006f83394d78d095baa5b003a6f5adf299baf47 | 2abce5ea7b6f613ed71b8f7188d0c2d967c41d64de7bd793688fe50593562e11 | 98dea39080f5 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | pass | e24809c5ba41239a746a7ec686997ad6c8010922 | 2abce5ea7b6f613ed71b8f7188d0c2d967c41d64de7bd793688fe50593562e11 | 98dea39080f5 | changes-requested | 13 | 0 | 0 | 11 | two telemetry requirements and eleven fixes came after the plan pass |
| 4 | plan | check | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 171bab120beb4f55d5e504c2a0e318cf701af883c408b68e19054b9f06f9fa88 | 19fc2b64a72b | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["proposal.md","What Changes"],"A crate is the unit of a layer. The table `ALLOWED_EDGES` holds each edge between two crates."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | D1 says ALLOWED_EDGES and real_workspace_has_no_violation enforce that a layer does not call the layer above it, and that a crate is the unit of a layer. But the transport layer and the connection layer are both in mu-client. No crate edge separates them, so the named test still passes if transport code calls the connection layer. |
| R-2 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["proposal.md","What Changes"],"A layer gives the layer above it types of its own for each error and each identity. It does not give strings to compare."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The proposal's rule says that the connection layer gives a type of its own for each identity. D8 applies it only to the journal id. The store hash and the server instance id stay strings in ClientEvent, and ConfigFollow compares them. D11 removes only the send entry from the identity row of Seams, and no decision records why. #570 then builds its binding types on these string identities. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The client library names no network transport"],"The crate `mu-client` SHALL depend on no crate of a network transport, such as a TLS library, a tailnet library or iroh."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The requirement bars any network transport crate from mu-client, but ALLOWED_CRATES checks declared dependencies only. The client-tls feature of connectrpc brings rustls into mu-client and the check still passes. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I7: The event stream gives no event with a number at or below the last one."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The test named for I7 cannot fail without the guard. The resume asks the server for events from the next number, so resume_after_cut_connection never passes an event at or below the last one. As written, I7 is also false across a Reset, which sets the last number to 0. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The configuration fetch tries again"],"The first wait SHALL be 100 milliseconds, and each next wait SHALL be twice the wait before it."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  | severity? blocker 0.61 | No test fixes the wait that follows a failure during a running wait. config_failed, which D7 moves, counts that failure, so the wait after 100 ms is 400 ms. The requirement says it is twice the wait before it, which is 200 ms. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Scenario: A send with no answer"],"the answer of the send is a refusal, and its cause is the error of the limit"] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The test that covers the scenario A send with no answer is a_send_with_no_answer_is_refused, a unit test of a queue that does no IO. It cannot prove that PortalClient::send turns a stalled call into a refusal with NoAnswer. The test that proves this today, send_with_no_answer_is_refused, is removed together with reply_of. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-connection/spec.md","Requirement: The verbs take the client rules from the client library"],"The source of `mu-cli` SHALL name only these parts of `mu-tui`: the run of the terminal client, its clock and the writer of a layout file."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | The planned tests of the mu_tui allowlist pass only a plain path. Three imports are the edges a token scan misses: the group use mu_tui::{run, timed}, the glob use mu_tui::*, and the rename use mu_tui as tui. The existing scan reads a brace group as a separate stream. |
| R-8 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D2: The transport is a trait that opens a stream of bytes"],"The stream is a boxed value that reads and writes as the Tokio traits state."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | D2 adds a second trait named Transport that opens a boxed byte stream, beside mu-core's Transport and ByteStream, with no mention of the clash or why the boxed stream type is not shared. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"#291 is first in the plan. A comment on #294 says that its sub-model `session` waits."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  | severity? should-fix 0.81 | The mitigation of the #294 risk rests on a comment on #294, but no task in tasks.md posts that comment or names #294. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I6: At most one wait of the configuration retry runs. Enforced: `crates/mu-client/src/config.rs` (new). Test: `one_wait_at_a_time`."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  |  | I6 must hold over any order of hashes, fetch replies, failures and wait ends, but one_wait_at_a_time checks only one order. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: The error is an enum with three kinds"],"The text of `NoAnswer` is `the server gave no answer in <n> s`, which is the text of `within` today."] | resolved | resolved in round 3 from fixed 9006f83394d78d095baa5b003a6f5adf299baf47 | 1 |  | severity? should-fix 0.83 | The text of NoAnswer prints whole seconds, so the 200 ms limit of the relay scenario reads 'the server gave no answer in 0 s'. No scenario and no entry of Not covered names a limit under 1 s. |
| R-12 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The messages of a reply stay the types of `mu-proto`."] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | No requirement carries this item of What Changes. It states what stays the same and asks for no behaviour. The non-goal of design.md records it, but no delta spec does. |
| R-13 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A new decision page, \\"Client layers\\", holds the table and the rules above."] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  | severity? should-fix 0.71 | No requirement carries the decision page Client layers. D11 and task 2.4 build it, but the layer rules that the goal asks to spec are only in that page and in D1, not in a delta spec. |
| R-14 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Reuse"],"The tests of the spans and the counts follow the test subscriber of `crates/mu-cli/tests/telemetry_engine.rs`."] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | D12 and task 8.1 read the spans of mu-client with the test subscriber of telemetry_engine.rs. That subscriber's span layer takes only the targets mu_core, mu_server and mu_cli, and a test there asserts that a span of the target mu_client makes no span. So the span scenarios cannot hold under the cited subscriber, and no task changes the filter. |
| R-15 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The client applies the time limit"],"`crates/mu-cli/src/client.rs` and `crates/mu-cli/src/reached.rs` do that with `connect_wait`, on a client with no limit of its own."] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | D5 says that client.rs of mu-cli uses a client with no limit of its own. At head, client.rs passes that same client to mu_tui::run, and run.rs of mu-tui loses its own limit in this change. As planned, the calls and sends of the terminal client then have no limit, and no test of the terminal client through mu-cli asserts the 30 s text. |
| R-16 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["dependency",["connectrpc@0.10.0","src/client/http2.rs"],108] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  | scope? deviates-design 0.66 | D2 replaces lazy_unix with lazy_with_connector as if no behaviour changes. But the connector of lazy_unix wraps a failed connect in a ConnectError that names the socket path. An open that gives a plain IO error becomes 'h2 connect failed: <error>', so the text of a failed connect changes. The proposal says that each other text stays the same. |
| R-17 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-connection/spec.md","Requirement: The configuration fetch tries again"],"It SHALL report only the first failure since the last apply."] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | With the new rule a failure during a wait is not counted, so after an apply while a wait runs the count stays 0 and two failures of the next hash are each reported. No planned test feeds that order. |
| R-18 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-connection/spec.md","Requirement: A call has a time limit"],"The text of the error SHALL give the limit in seconds, or in milliseconds for a limit that is not whole seconds."] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | The text of NoAnswer is tested at 30 s and 200 ms only. A test of whole seconds that checks as_secs() == 0 passes both and prints 1 s for a limit of 1500 ms. |
| R-19 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-client/src/lib.rs",715] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | A position is now a number from the caller. The resume asks for last + 1, which overflows for a position at u64::MAX: a panic in a debug build, a request from 0 in a release build. No test gives that position. |
| R-20 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","5. The queue of the sends"],"Add the property tests `one_send_of_a_world_is_released`, `each_send_ends_one_time`, `sends_of_a_world_keep_their_order` and `identities_do_not_repeat` of I1 to I4."] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | Task 5.1 names the property tests of I1 to I4 but not the calls that they run. If the generator holds no lost(), no second answer and no answer for a send that waits, I2 and I1 hold trivially. |
| R-21 | 3 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I7: Since the last reset, the event stream gives no event with a number at or below the last one."] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  |  | I7 is a monotonic claim over any order of numbers and resets, and its planned test gives three fixed numbers. |
| R-22 | 3 | 3 | suggestion | in-change |  | ["artifact",["specs/client-connection/spec.md","Requirement: The verbs take the client rules from the client library"],"The source of `mu-cli` SHALL name only these parts of `mu-tui`"] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  | severity? should-fix 0.81 | The source rule plans tests for use mu_tui as tui, but a rename through a group, use mu_tui::{self as tui}, names the whole crate under another name and no test or Not covered entry names it. |
| R-23 | 3 | 3 | suggestion | in-change |  | ["path","crates/mu-cli/tests/workspace_boundary.rs",1161] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  | severity? should-fix 0.80 | The link test reads the resolve of the whole workspace, whose features are the union of every member. If another member turns on server-tls of connectrpc in its own manifest, the test reports that mu-client links rustls. |
| R-24 | 3 | 3 | suggestion | in-change |  | ["artifact",["specs/client-connection/spec.md","Requirement: The client library reports the opens and the losses"],"with `mu.stream.end` equal to `ended` or `failed`."] | fixed | 476b57acd9dccc6570cd06d09318a1ff86fa5b20 | 3 |  | severity? should-fix 0.66 | The sum mu.client.stream.losses has the value ended for a clean end, but no scenario and no planned test count a clean end, so a cause that always writes failed passes. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/client-core/.openspec.yaml | ddb68da65042b87b5ee2e2af19eed79033bc66e7 |  |
| openspec/changes/client-core/clarify.md | 80d5550a8eade88d53545fcc790726c695d4ad97 |  |
| openspec/changes/client-core/design.md | 2e1072b5f3bb128347abd51e49575d336826c1f7 |  |
| openspec/changes/client-core/proposal.md | 8dacf506c3fa1022e68a83b3c288978c05971ede |  |
| openspec/changes/client-core/specs/client-connection/spec.md | d2b253e4129a24df29640aa3cf46e5a5691c7c32 |  |
| openspec/changes/client-core/specs/terminal-client/spec.md | cd92cae3b23aceb0e94a6858ee5d50ea09bd6582 |  |
| openspec/changes/client-core/tasks.md | sha256:768e65cf8bd4b7e1fd04917fbbec1b13ca0a9b8e7331c85a18d0b814d0455c34 |  |
